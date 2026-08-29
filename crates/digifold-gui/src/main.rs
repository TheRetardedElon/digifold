#![windows_subsystem = "windows"]

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use digifold_core::address::encode_dogecoin_uri;
use digifold_core::backend::{BackendKind, ChainSource, Utxo};
use digifold_core::electrum::ElectrumClient;
use digifold_core::invoices::{InvoiceBook, InvoiceKind, InvoiceLabel};
use digifold_core::keys::{derive_receive, mnemonic_new, seed_from_mnemonic};
use digifold_core::rpc::{NodeClient, RpcConfig};
use digifold_core::store::{default_wallet_path, load_mnemonic, save_mnemonic};
use digifold_core::Network;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn gold() -> Color32 {
    Color32::from_rgb(218, 175, 70)
}
fn dim() -> Color32 {
    Color32::from_rgb(160, 150, 130)
}
fn bg() -> Color32 {
    Color32::from_rgb(12, 12, 16)
}

#[derive(Clone)]
struct ChainSnap {
    ok: bool,
    text: String,
    confirmed: u64,
    unconfirmed: u64,
    utxos: Vec<Utxo>,
    gen: u64,
}

impl Default for ChainSnap {
    fn default() -> Self {
        Self {
            ok: false,
            text: "connecting…".into(),
            confirmed: 0,
            unconfirmed: 0,
            utxos: Vec::new(),
            gen: 0,
        }
    }
}

fn probe_chain(kind: BackendKind, net: Network, address: &str) -> ChainSnap {
    match kind {
        BackendKind::Light => match ElectrumClient::default().snapshot(address) {
            Ok((tip, bal, utxos)) => {
                let mut text = format!("height {}  ({})", tip.height, tip.source);
                if !address.is_empty() {
                    text = format!(
                        "{text}   on-chain {:.8} DOGE",
                        bal.confirmed_koinu as f64 / 100_000_000.0
                    );
                }
                ChainSnap {
                    ok: true,
                    text,
                    confirmed: bal.confirmed_koinu,
                    unconfirmed: bal.unconfirmed_koinu,
                    utxos,
                    gen: 0,
                }
            }
            Err(e) => ChainSnap {
                ok: false,
                text: e.to_string(),
                ..ChainSnap::default()
            },
        },
        BackendKind::LocalCore => match NodeClient::new(RpcConfig::for_network(net)).tip() {
            Ok(t) => ChainSnap {
                ok: true,
                text: format!("height {}  ({})", t.height, t.source),
                ..ChainSnap::default()
            },
            Err(e) => ChainSnap {
                ok: false,
                text: e.to_string(),
                ..ChainSnap::default()
            },
        },
    }
}

enum Screen {
    Lock,
    Wallet,
}

struct App {
    screen: Screen,
    net: Network,
    pass: String,
    pass2: String,
    status: String,
    mnemonic_once: Option<String>,
    address: String,
    send_to: String,
    send_amt: String,
    inv_amt: String,
    inv_out: String,
    inv_memo: String,
    inv_label: InvoiceLabel,
    invoices: InvoiceBook,
    last_ingest_gen: u64,
    backend: BackendKind,
    chain: Arc<Mutex<ChainSnap>>,
    cached: ChainSnap,
    probing: Arc<AtomicBool>,
    probe_gen: Arc<AtomicU64>,
    last_probe: Instant,
}

impl App {
    fn new() -> Self {
        Self {
            screen: Screen::Lock,
            net: Network::Main,
            pass: String::new(),
            pass2: String::new(),
            status: String::new(),
            mnemonic_once: None,
            address: String::new(),
            send_to: String::new(),
            send_amt: String::new(),
            inv_amt: String::new(),
            inv_out: String::new(),
            inv_memo: String::new(),
            inv_label: InvoiceLabel::Sale,
            invoices: InvoiceBook::load(),
            last_ingest_gen: 0,
            backend: BackendKind::Light,
            chain: Arc::new(Mutex::new(ChainSnap::default())),
            cached: ChainSnap::default(),
            probing: Arc::new(AtomicBool::new(false)),
            probe_gen: Arc::new(AtomicU64::new(0)),
            last_probe: Instant::now() - Duration::from_secs(60),
        }
    }

    fn kick_probe(&mut self) {
        self.last_probe = Instant::now() - Duration::from_secs(60);
    }

    fn refresh_address(&mut self) {
        let path = default_wallet_path();
        match load_mnemonic(&path, &self.pass) {
            Ok((net, m)) => {
                self.net = net;
                match seed_from_mnemonic(&m, "").and_then(|s| derive_receive(net, &s, 0, 0))
                {
                    Ok((_, addr)) => {
                        self.address = addr;
                        self.status.clear();
                        self.kick_probe();
                    }
                    Err(e) => self.status = e.to_string(),
                }
            }
            Err(e) => self.status = e.to_string(),
        }
    }

    fn create_wallet(&mut self) {
        if self.pass.is_empty() || self.pass != self.pass2 {
            self.status = "passphrase missing or mismatch".into();
            return;
        }
        let path = default_wallet_path();
        if path.exists() {
            self.status = format!("wallet already exists at {}", path.display());
            return;
        }
        match mnemonic_new(12) {
            Ok(m) => match save_mnemonic(&path, &m, self.net, &self.pass) {
                Ok(()) => {
                    self.mnemonic_once = Some(m);
                    self.screen = Screen::Wallet;
                    self.refresh_address();
                    self.status = "wallet created — write the words down, they show once".into();
                }
                Err(e) => self.status = e.to_string(),
            },
            Err(e) => self.status = e.to_string(),
        }
    }

    fn unlock(&mut self) {
        let path = default_wallet_path();
        match load_mnemonic(&path, &self.pass) {
            Ok(_) => {
                self.screen = Screen::Wallet;
                self.invoices = InvoiceBook::load();
                self.refresh_address();
            }
            Err(_) => self.status = "could not unlock (wrong passphrase?)".into(),
        }
    }

    fn save_invoices(&mut self) {
        if let Err(e) = self.invoices.save() {
            self.status = format!("could not save invoices: {e}");
        }
    }

    fn maybe_ingest(&mut self) {
        if self.cached.gen == 0 || self.cached.gen == self.last_ingest_gen {
            return;
        }
        if self.address.is_empty() || !self.cached.ok {
            self.last_ingest_gen = self.cached.gen;
            return;
        }
        if self.invoices.ingest_received(&self.address, &self.cached.utxos) {
            self.save_invoices();
        }
        self.last_ingest_gen = self.cached.gen;
    }

    fn spawn_probe(&mut self, ctx: &egui::Context) {
        if self.last_probe.elapsed() < Duration::from_secs(12) {
            return;
        }
        if self
            .probing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        self.last_probe = Instant::now();
        let net = self.net;
        let kind = self.backend;
        let addr = self.address.clone();
        let slot = Arc::clone(&self.chain);
        let probing = Arc::clone(&self.probing);
        let gen = Arc::clone(&self.probe_gen);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut snap = probe_chain(kind, net, &addr);
            snap.gen = gen.fetch_add(1, Ordering::SeqCst) + 1;
            if let Ok(mut g) = slot.lock() {
                *g = snap;
            }
            probing.store(false, Ordering::SeqCst);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.spawn_probe(ctx);
        if let Ok(g) = self.chain.try_lock() {
            self.cached = g.clone();
        }
        self.maybe_ingest();
        ctx.request_repaint_after(Duration::from_millis(250));

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(RichText::new("DIGIFOLD").color(gold()).size(22.0).strong());
                ui.label(RichText::new("  Dogecoin ledger").color(dim()).size(14.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(&self.cached.text)
                            .color(if self.cached.ok {
                                gold()
                            } else {
                                Color32::from_rgb(200, 90, 70)
                            })
                            .size(13.0),
                    );
                });
            });
            ui.add_space(8.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);
            match self.screen {
                Screen::Lock => self.ui_lock(ui),
                Screen::Wallet => self.ui_wallet(ui),
            }
            if !self.status.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new(&self.status).color(dim()));
            }
        });
    }
}

impl App {
    fn ui_lock(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(
                "Keys stay on this PC. Sync is the public Dogecoin chain (Electrum by default). No website required.",
            )
            .color(dim()),
        );
        ui.add_space(16.0);
        ui.label("Passphrase");
        ui.add(egui::TextEdit::singleline(&mut self.pass).password(true).desired_width(360.0));
        let exists = default_wallet_path().exists();
        if !exists {
            ui.label("Repeat passphrase");
            ui.add(egui::TextEdit::singleline(&mut self.pass2).password(true).desired_width(360.0));
            ui.add_space(8.0);
            if ui
                .add(egui::Button::new(RichText::new("Create wallet").color(Color32::BLACK)).fill(gold()))
                .clicked()
            {
                self.create_wallet();
            }
        } else {
            ui.add_space(8.0);
            if ui
                .add(egui::Button::new(RichText::new("Unlock").color(Color32::BLACK)).fill(gold()))
                .clicked()
            {
                self.unlock();
            }
            ui.label(
                RichText::new(format!("{}", default_wallet_path().display()))
                    .color(dim())
                    .small(),
            );
        }
    }

    fn ui_wallet(&mut self, ui: &mut egui::Ui) {
        if let Some(m) = &self.mnemonic_once.clone() {
            ui.group(|ui| {
                ui.label(
                    RichText::new("Write these 12 words down. They will not be shown again.").color(gold()),
                );
                ui.label(RichText::new(m).monospace().size(14.0));
                if ui.button("I wrote them down").clicked() {
                    self.mnemonic_once = None;
                }
            });
            ui.add_space(8.0);
        }

        ui.horizontal(|ui| {
            ui.label("Sync");
            if ui
                .selectable_label(self.backend == BackendKind::Light, "Light (no local node)")
                .clicked()
            {
                self.backend = BackendKind::Light;
                self.kick_probe();
            }
            if ui
                .selectable_label(self.backend == BackendKind::LocalCore, "This PC (Core Pro)")
                .clicked()
            {
                self.backend = BackendKind::LocalCore;
                self.kick_probe();
            }
            ui.separator();
            ui.label(
                RichText::new(match self.net {
                    Network::Main => "mainnet",
                    Network::Test => "testnet",
                })
                .color(dim()),
            );
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new("On-chain").color(gold()).size(16.0));
            ui.label(
                RichText::new(format!("{:.8} DOGE", self.cached.confirmed as f64 / 1e8))
                    .size(18.0)
                    .strong(),
            );
            if self.cached.unconfirmed != 0 {
                ui.label(
                    RichText::new(format!(
                        "(+{:.8} unconfirmed)",
                        self.cached.unconfirmed as f64 / 1e8
                    ))
                    .color(dim()),
                );
            }
        });
        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(RichText::new("Your address").color(gold()).size(16.0));
            ui.label(
                RichText::new("One wallet, one address. Give this to whoever is paying you.")
                    .color(dim())
                    .small(),
            );
            ui.add_space(6.0);
            if self.address.is_empty() {
                ui.label(RichText::new("unlocking…").color(dim()));
            } else {
                ui.label(
                    RichText::new(&self.address)
                        .monospace()
                        .size(18.0)
                        .color(gold()),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(RichText::new("Copy address").color(Color32::BLACK)).fill(gold()))
                    .clicked()
                {
                    ui.ctx().copy_text(self.address.clone());
                    self.status = "address copied".into();
                }
                ui.label(RichText::new("P2PKH  m/44'/3'/0'/0/0").color(dim()).small());
            });
        });

        ui.add_space(10.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.ui_invoices(ui);
            ui.add_space(12.0);
            ui.collapsing(RichText::new("Send").color(gold()).size(16.0), |ui| {
                ui.label("To (Dogecoin address)");
                ui.text_edit_singleline(&mut self.send_to);
                ui.label("Amount (DOGE)");
                ui.text_edit_singleline(&mut self.send_amt);
                if ui.button("Sign & broadcast").clicked() {
                    self.status = "send not wired yet — coin select + P2PKH sign is next".into();
                }
            });
        });
    }

    fn ui_invoices(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Invoices").color(gold()).size(16.0));
        ui.label(
            RichText::new(
                "Received coins land here. Label them: transfer (just sent) vs sale (they bought something). Memo is yours.",
            )
            .color(dim())
            .small(),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("New request  amount (DOGE)");
            ui.add(egui::TextEdit::singleline(&mut self.inv_amt).desired_width(100.0));
            ui.label("as");
            egui::ComboBox::from_id_salt("new-inv-label")
                .selected_text(self.inv_label.as_str())
                .show_ui(ui, |ui| {
                    for l in InvoiceLabel::ALL {
                        ui.selectable_value(&mut self.inv_label, l, l.as_str());
                    }
                });
            ui.label("memo");
            ui.add(egui::TextEdit::singleline(&mut self.inv_memo).desired_width(160.0));
            if ui.button("Create request").clicked() {
                self.create_request();
            }
        });
        if !self.inv_out.is_empty() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.inv_out).monospace().small());
                if ui.button("Copy URI").clicked() {
                    ui.ctx().copy_text(self.inv_out.clone());
                    self.status = "invoice URI copied".into();
                }
            });
        }

        ui.add_space(8.0);
        if self.invoices.items.is_empty() {
            ui.label(
                RichText::new("Nothing yet. Incoming DOGE (including from MyDoge) shows up as received.")
                    .color(dim()),
            );
            return;
        }

        let mut dirty = false;
        let mut status: Option<String> = None;
        egui::Grid::new("invoices")
            .striped(true)
            .min_col_width(56.0)
            .show(ui, |ui| {
                ui.label(RichText::new("kind").color(dim()).small());
                ui.label(RichText::new("DOGE").color(dim()).small());
                ui.label(RichText::new("label").color(dim()).small());
                ui.label(RichText::new("memo").color(dim()).small());
                ui.label(RichText::new("tx / status").color(dim()).small());
                ui.end_row();
                for i in 0..self.invoices.items.len() {
                    let kind = self.invoices.items[i].kind;
                    ui.label(kind.as_str());
                    ui.label(format!(
                        "{:.8}",
                        self.invoices.items[i].amount_koinu as f64 / 1e8
                    ));
                    let mut lab = self.invoices.items[i].label;
                    egui::ComboBox::from_id_salt(format!("lab-{i}"))
                        .selected_text(lab.as_str())
                        .show_ui(ui, |ui| {
                            for l in InvoiceLabel::ALL {
                                ui.selectable_value(&mut lab, l, l.as_str());
                            }
                        });
                    if lab != self.invoices.items[i].label {
                        self.invoices.items[i].label = lab;
                        dirty = true;
                    }
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.invoices.items[i].memo)
                                .desired_width(180.0),
                        )
                        .changed()
                    {
                        dirty = true;
                    }
                    let it = &self.invoices.items[i];
                    match (&it.txid, it.height, it.kind) {
                        (Some(txid), h, _) => {
                            let short = if txid.len() > 16 {
                                format!("{}…{}", &txid[..8], &txid[txid.len() - 6..])
                            } else {
                                txid.clone()
                            };
                            let extra = if h <= 0 {
                                " unconf".to_string()
                            } else {
                                format!(" #{h}")
                            };
                            if ui.link(RichText::new(format!("{short}{extra}")).monospace().small()).clicked()
                            {
                                ui.ctx().copy_text(txid.clone());
                                status = Some("txid copied".into());
                            }
                        }
                        (None, _, InvoiceKind::Request) => {
                            ui.label(RichText::new("open request").color(dim()).small());
                        }
                        _ => {
                            ui.label(RichText::new("—").color(dim()));
                        }
                    }
                    ui.end_row();
                }
            });
        if dirty {
            self.save_invoices();
        }
        if let Some(s) = status {
            self.status = s;
        }
    }

    fn create_request(&mut self) {
        if self.address.is_empty() {
            self.status = "no address yet".into();
            return;
        }
        let amt = self.inv_amt.trim();
        let parsed = if amt.is_empty() {
            Ok(None)
        } else {
            amt.parse::<f64>()
                .map_err(|_| "amount must be a number (DOGE)")
                .and_then(|v| {
                    if v > 0.0 {
                        Ok(Some(v))
                    } else {
                        Err("amount must be positive")
                    }
                })
        };
        match parsed {
            Ok(doge) => {
                let uri = encode_dogecoin_uri(&self.address, doge);
                let koinu = doge.map(|d| (d * 1e8).round() as u64).unwrap_or(0);
                self.invoices.add_request(
                    &self.address,
                    koinu,
                    uri.clone(),
                    self.inv_label,
                    self.inv_memo.clone(),
                );
                self.inv_out = uri;
                self.save_invoices();
                self.status = "payment request created — copy the URI".into();
            }
            Err(e) => self.status = e.into(),
        }
    }
}

fn apply_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = bg();
    visuals.panel_fill = bg();
    visuals.override_text_color = Some(Color32::from_rgb(230, 220, 200));
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(28, 26, 22);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(40, 36, 28);
    visuals.selection.stroke = Stroke::new(1.0, gold());
    ctx.set_visuals(visuals);
}

fn load_icon() -> Option<egui::IconData> {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/digifold.png")).ok()
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(Vec2::new(900.0, 720.0))
        .with_min_inner_size(Vec2::new(640.0, 480.0))
        .with_title("Digifold");
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let opts = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Digifold",
        opts,
        Box::new(|cc| {
            apply_visuals(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}
