(function () {
  const path = location.pathname.replace(/\/+$/, "") || "/";
  const file = path.split("/").pop() || "index.html";
  document.querySelectorAll(".side a[href]").forEach((a) => {
    const href = a.getAttribute("href") || "";
    const name = href.split("/").pop();
    if (name === file || (file === "" && name === "index.html")) a.classList.add("active");
  });
  const toggle = document.querySelector(".nav-toggle");
  const side = document.querySelector(".side");
  if (toggle && side) {
    toggle.addEventListener("click", () => side.classList.toggle("open"));
    document.addEventListener("click", (e) => {
      if (!side.contains(e.target) && !toggle.contains(e.target)) side.classList.remove("open");
    });
  }
  if (window.mermaid) {
    mermaid.initialize({
      startOnLoad: true,
      theme: "dark",
      securityLevel: "loose",
      flowchart: { curve: "basis", htmlLabels: true, useMaxWidth: true },
      themeVariables: {
        primaryColor: "#1a1712",
        primaryTextColor: "#f3ead8",
        primaryBorderColor: "#daaf46",
        lineColor: "#daaf46",
        secondaryColor: "#14120e",
        tertiaryColor: "#0b0a08",
        background: "#0b0a08",
        mainBkg: "#1a1712",
        nodeBorder: "#5c5340",
        clusterBkg: "#14120e",
        clusterBorder: "#3a3428",
        titleColor: "#f3ead8",
        edgeLabelBackground: "#14120e",
      },
    });
  }
})();
