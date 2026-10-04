import "./style.css";

const platforms = ["Linux GNOME + Wayland", "Windows", "macOS"];

const platformMarkup = platforms
  .map(
    (platform, index) => `
      <li class="platform-row">
        <span class="platform-index">0${index + 1}</span>
        <span>${platform}</span>
        <span class="platform-state">Initial target</span>
      </li>
    `,
  )
  .join("");

const app = document.querySelector<HTMLDivElement>("#app");

if (!app) {
  throw new Error("Landing page root element was not found");
}

app.innerHTML = `
  <header class="site-header">
    <a class="wordmark" href="/" aria-label="Kadivox home">kadivox<span>.</span></a>
    <span class="header-note">A desktop foundation in progress</span>
  </header>
  <main>
    <section class="intro" aria-labelledby="page-title">
      <p class="eyebrow"><span class="status-dot"></span> Local-first, by design</p>
      <h1 id="page-title">Kadivox</h1>
      <p class="summary">A local-first desktop control layer for AI agents, attention, multi-monitor workflows, and digital wellbeing.</p>
      <p class="disclaimer">Early development. Product capabilities are not yet implemented.</p>
    </section>
    <section class="platforms" aria-labelledby="platform-title">
      <div class="section-heading">
        <p class="eyebrow">Initial platform scope</p>
        <h2 id="platform-title">Starting with three.</h2>
      </div>
      <ul class="platform-list">${platformMarkup}</ul>
    </section>
  </main>
  <footer class="site-footer">
    <span>Independent desktop software, in active development.</span>
    <span>Privacy-first direction · No account planned</span>
  </footer>
`;
