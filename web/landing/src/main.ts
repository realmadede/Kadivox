import "./style.css";

const app = document.querySelector<HTMLDivElement>("#app");

if (!app) {
  throw new Error("Landing page root element was not found");
}

const isDownloadPage = window.location.pathname.replace(/\/+$/, "") === "/download";

const header = `
  <header class="site-header">
    <a class="wordmark" href="/" aria-label="Kadivox home"><img src="/branding/logo-mark.svg" alt="" /><span>Kadivox</span></a>
    <nav class="site-nav" aria-label="Main navigation">
      <a href="/#approach">Approach</a>
      <a href="/#platforms">Platforms</a>
      <a class="nav-download" href="/download">Download <span aria-hidden="true">↗</span></a>
    </nav>
  </header>
`;

const footer = `
  <footer class="site-footer">
    <a class="wordmark footer-wordmark" href="/" aria-label="Kadivox home"><img src="/branding/logo-mark.svg" alt="" /><span>Kadivox</span></a>
    <span>Local-first by direction. Early development.</span>
    <span class="footer-privacy">Privacy is part of the architecture.</span>
  </footer>
`;

if (isDownloadPage) {
  app.innerHTML = `
    ${header}
    <main class="download-page">
      <section class="download-intro" aria-labelledby="download-title">
        <p class="eyebrow"><span class="eyebrow-line"></span> Kadivox downloads</p>
        <h1 id="download-title">A place for<br />what comes next.</h1>
        <p class="download-summary">Desktop builds are not available yet. Kadivox is in its foundation phase.</p>
      </section>
      <section class="download-grid" aria-label="Planned platform downloads">
        <article class="download-card">
          <span class="card-index">01 / LINUX</span>
          <img class="platform-logo platform-logo-linux" src="/platforms/linux-tux.svg" alt="Tux, the Linux mascot" />
          <h2>Linux</h2>
          <p class="platform-detail">GNOME + Wayland</p>
          <p class="platform-status">Initial target · Integration not started</p>
          <button class="download-action" disabled aria-describedby="linux-note">Download unavailable</button>
          <span id="linux-note" class="availability-note">No installer published</span>
        </article>
        <article class="download-card">
          <span class="card-index">02 / WINDOWS</span>
          <img class="platform-logo platform-logo-windows" src="/platforms/windows.svg" alt="Windows logo" />
          <h2>Windows</h2>
          <p class="platform-detail">Windows desktop</p>
          <p class="platform-status">Initial target · Integration not started</p>
          <button class="download-action" disabled aria-describedby="windows-note">Download unavailable</button>
          <span id="windows-note" class="availability-note">No installer published</span>
        </article>
        <article class="download-card">
          <span class="card-index">03 / MACOS</span>
          <img class="platform-logo platform-logo-apple" src="/platforms/apple.svg" alt="Apple logo" />
          <h2>macOS</h2>
          <p class="platform-detail">Apple Silicon · Intel</p>
          <p class="platform-status">Initial target · Integration not started</p>
          <button class="download-action" disabled aria-describedby="mac-note">Download unavailable</button>
          <span id="mac-note" class="availability-note">No installer published</span>
        </article>
      </section>
      <p class="download-footnote">Platform listings describe initial targets only. Compatibility, signing, and installers are not yet available.</p>
    </main>
    ${footer}
  `;
} else {
  app.innerHTML = `
    ${header}
    <main>
      <section class="hero" aria-labelledby="hero-title">
        <div class="hero-copy">
          <p class="eyebrow"><span class="eyebrow-line"></span> A calmer desktop layer</p>
          <h1 id="hero-title">Your desktop,<br /><span>quietly in sync.</span></h1>
          <p class="hero-summary">A local-first control layer for AI-agent workflows, desktop awareness, multi-monitor work, and digital wellbeing.</p>
          <div class="hero-actions">
            <a class="primary-link" href="/download">Explore downloads <span aria-hidden="true">↗</span></a>
            <span class="availability-label"><span class="availability-dot"></span> Foundation in progress</span>
          </div>
          <p class="hero-platforms">Linux <span>GNOME + Wayland</span><i></i> Windows <i></i> macOS</p>
        </div>
        <div class="hero-art" aria-label="Illustrative desktop concept with a Kadivox capsule preview">
          <div class="art-orbit orbit-one"></div>
          <div class="art-orbit orbit-two"></div>
          <div class="desktop-scene">
            <div class="scene-toolbar"><span></span><span></span><span></span><span class="toolbar-label">Workspace concept</span></div>
            <div class="scene-content">
              <div class="scene-sidebar"><b></b><b></b><b></b><b></b><b></b></div>
              <div class="scene-editor">
                <div class="editor-tab"><span></span><span></span></div>
                <div class="code-lines"><i></i><i></i><i></i><i></i><i></i><i></i></div>
                <div class="editor-footer"><span></span><span></span></div>
              </div>
              <div class="scene-panel"><span></span><i></i><i></i><i></i></div>
            </div>
          </div>
          <div class="capsule-demo" id="capsule-demo" data-state="working" aria-live="polite">
            <img class="capsule-mark" src="/branding/logo-mark.svg" alt="" />
            <span class="capsule-signal"><i></i></span>
            <span class="capsule-wordmark">kadivox</span>
            <span class="capsule-divider"></span>
            <span class="capsule-message" id="capsule-message">A session is in progress</span>
            <span class="capsule-check" aria-hidden="true">✓</span>
          </div>
          <div class="scene-caption"><span>ILLUSTRATIVE PREVIEW</span><span>Not connected to an agent</span></div>
          <button class="demo-control" id="demo-control" type="button" aria-label="Show next capsule preview state">Cycle capsule preview <span aria-hidden="true">↻</span></button>
        </div>
      </section>
      <section class="principles" id="approach" aria-labelledby="principles-title">
        <div class="section-kicker"><span>01</span><span>Designed to stay in its place</span></div>
        <div class="principles-body">
          <h2 id="principles-title">Present when useful.<br /><em>Quiet when not.</em></h2>
          <div class="principle-copy">
            <p>Kadivox is being shaped as a small, local-first layer around the work already happening on your desktop. Its visual language is deliberately calm: information can come forward, then return to the background.</p>
            <p>Agent awareness, approvals, and wellbeing tools are planned, not implemented. This preview demonstrates a possible interaction rhythm only.</p>
          </div>
        </div>
      </section>
      <section class="platform-section" id="platforms" aria-labelledby="platforms-title">
        <div class="section-kicker"><span>02</span><span>Initial platform scope</span></div>
        <div class="platform-heading">
          <h2 id="platforms-title">Three starting points.</h2>
          <a href="/download" class="text-link">View download status <span aria-hidden="true">↗</span></a>
        </div>
        <div class="platform-list">
          <div class="platform-row"><span class="platform-number">01</span><div><h3>Linux</h3><p>GNOME + Wayland</p></div><span class="platform-tag">Planned</span></div>
          <div class="platform-row"><span class="platform-number">02</span><div><h3>Windows</h3><p>Desktop foundation</p></div><span class="platform-tag">Planned</span></div>
          <div class="platform-row"><span class="platform-number">03</span><div><h3>macOS</h3><p>Apple Silicon · Intel</p></div><span class="platform-tag">Planned</span></div>
        </div>
        <p class="platform-caveat">No platform integrations, compatibility testing, or installers are available yet. Other Linux desktop environments are future targets.</p>
      </section>
      <section class="closing-band">
        <p class="eyebrow"><span class="eyebrow-line"></span> Built around your desktop</p>
        <h2>Useful by intention.<br /><span>Quiet by default.</span></h2>
        <a class="primary-link" href="/download">See platform status <span aria-hidden="true">↗</span></a>
      </section>
    </main>
    ${footer}
  `;

  const capsule = document.querySelector<HTMLDivElement>("#capsule-demo");
  const message = document.querySelector<HTMLSpanElement>("#capsule-message");
  const demoControl = document.querySelector<HTMLButtonElement>("#demo-control");
  const previewStates = [
    { state: "working", message: "A session is in progress" },
    { state: "approval", message: "A request needs review" },
    { state: "complete", message: "The session is complete" },
  ];
  let previewIndex = 0;

  demoControl?.addEventListener("click", () => {
    previewIndex = (previewIndex + 1) % previewStates.length;
    const preview = previewStates[previewIndex];
    capsule?.setAttribute("data-state", preview.state);
    if (message) message.textContent = preview.message;
  });
}
