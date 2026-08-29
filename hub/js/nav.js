(function () {
  const base = document.body.dataset.base || ".";
  const html = `
  <div class="brand">
    <a href="${base}/index.html">
      <div class="brand-mark"><span class="dot"></span> DIGIFOLD</div>
      <div class="brand-sub">Wallet · ledger · Dogecoin A→B</div>
    </a>
  </div>
  <h3>Start here</h3>
  <a href="${base}/index.html">Hub home</a>
  <a href="${base}/pages/00-what-a-wallet-is.html">00 · What a wallet is</a>
  <a href="${base}/pages/01-topology.html">01 · Topology</a>
  <a href="${base}/pages/02-utxo-and-balance.html">02 · UTXO &amp; balance</a>
  <h3>Money movement</h3>
  <a href="${base}/pages/03-receive.html">03 · Someone pays you</a>
  <a href="${base}/pages/04-send.html">04 · You pay someone</a>
  <a href="${base}/pages/12-getting-coins.html">12 · Getting coins</a>
  <h3>Network</h3>
  <a href="${base}/pages/05-sync-backends.html">05 · Light · Core · P2P</a>
  <a href="${base}/pages/09-talk-to-the-network.html">09 · Talk to the network</a>
  <a href="${base}/pages/10-independent-wallets.html">10 · Independent wallets</a>
  <a href="${base}/pages/11-ports-and-layers.html">11 · Ports &amp; layers</a>
  <h3>Product</h3>
  <a href="${base}/pages/06-invoices.html">06 · Invoices</a>
  <a href="${base}/pages/07-keys-and-safety.html">07 · Keys &amp; safety</a>
  <a href="${base}/pages/08-build-status.html">08 · Built vs next</a>
  <h3>Reference</h3>
  <a href="${base}/pages/13-glossary.html">13 · Glossary</a>
  `;
  const el = document.getElementById("dochub-nav");
  if (el) el.innerHTML = html;
})();
