import { useState } from "react";

const C = {
  bg: "#fafaf8",
  surface: "#ffffff",
  card: "#f5f5f0",
  border: "#e5e5dc",
  borderActive: "#c5dcc8",
  text: "#1a1a1a",
  textBody: "#3a3a3a",
  dim: "#888880",
  faint: "#c8c8c0",
  green: "#16a34a",
  greenSoft: "#dcfce7",
  greenBorder: "#86efac",
  red: "#dc2626",
  redSoft: "#fee2e2",
  amber: "#d97706",
  amberSoft: "#fef3c7",
  blue: "#2563eb",
  blueSoft: "#dbeafe",
  purple: "#7c3aed",
  purpleSoft: "#ede9fe",
  teal: "#0d9488",
  tealSoft: "#ccfbf1",
};
const MONO = "'JetBrains Mono','Fira Code','SF Mono',monospace";
const SERIF = "'Georgia','Palatino','Times New Roman',serif";
const SANS = "'SF Pro Display',-apple-system,BlinkMacSystemFont,sans-serif";

const Badge = ({ color, bg, children }) => (
  <span style={{
    display: "inline-flex", padding: "3px 10px", borderRadius: 12,
    fontSize: 11, fontFamily: SANS, fontWeight: 600,
    background: bg, color,
  }}>{children}</span>
);

const H2 = ({ children, color = C.text }) => (
  <h2 style={{ fontFamily: SERIF, fontSize: 22, fontWeight: 700, color, margin: "0 0 6px", letterSpacing: -0.3 }}>{children}</h2>
);

const H3 = ({ children, color = C.text }) => (
  <h3 style={{ fontFamily: SANS, fontSize: 15, fontWeight: 700, color, margin: "0 0 4px" }}>{children}</h3>
);

const Body = ({ children }) => (
  <p style={{ fontFamily: SANS, fontSize: 13.5, color: C.textBody, lineHeight: 1.75, margin: "0 0 12px" }}>{children}</p>
);

const Card = ({ children, accent, style: s }) => (
  <div style={{
    background: C.surface, borderRadius: 10, padding: "18px 20px",
    border: `1px solid ${C.border}`,
    borderLeft: accent ? `4px solid ${accent}` : undefined,
    ...s,
  }}>{children}</div>
);

const sections = [
  { id: "model", label: "The Model", icon: "📐" },
  { id: "repo", label: "Repo Structure", icon: "📦" },
  { id: "license", label: "Licensing", icon: "⚖️" },
  { id: "tiers", label: "Monetization", icon: "💰" },
  { id: "trust", label: "Trust Playbook", icon: "🔒" },
  { id: "community", label: "Community", icon: "👥" },
  { id: "timeline", label: "Launch Plan", icon: "🚀" },
];

const ModelSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>The Bitwarden Playbook — Adapted for lameduck</H2>
      <Body>
        Bitwarden is the closest analogy to what lameduck needs to become. They won the consumer password manager market 
        against 1Password and LastPass by doing exactly three things: fully open source code, a self-hostable local vault option, 
        and third-party security audits published publicly. lameduck should follow the same path — but for AI agent credentials 
        instead of passwords.
      </Body>
    </div>

    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
      <Card accent={C.blue}>
        <H3 color={C.blue}>Bitwarden's Model</H3>
        <Body>Free open-source core that runs locally. Paid cloud sync at $10/year (individual) or $4/user/month (teams). All client code + server code is on GitHub. Independent Cure53 audits published annually. Zero-knowledge architecture. SOC 2/SOC 3 certified.</Body>
        <Badge color={C.blue} bg={C.blueSoft}>$100M+ ARR</Badge>
      </Card>
      <Card accent={C.green}>
        <H3 color={C.green}>lameduck's Adaptation</H3>
        <Body>Free open-source proxy + vault that runs locally. Paid menu bar app at $5/month (consumer) or $20/month (pro). All proxy code + policy engine on GitHub. Commission Cure53 audit pre-launch. Zero-knowledge: credentials never leave localhost in free tier.</Body>
        <Badge color={C.green} bg={C.greenSoft}>Target: 10K users in 6 months</Badge>
      </Card>
    </div>

    <Card accent={C.purple}>
      <H3 color={C.purple}>The Open-Core Split — What's Free vs. Paid</H3>
      <Body>
        The critical decision is where to draw the line. The rule: anything that touches security enforcement must be free and open source. 
        You cannot charge for the thing that protects people — that destroys trust. You charge for convenience, polish, and multi-device features 
        that sit on top of the security core.
      </Body>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12, marginTop: 8 }}>
        <div style={{ background: C.greenSoft, borderRadius: 8, padding: "14px 16px", border: `1px solid ${C.greenBorder}` }}>
          <div style={{ fontFamily: SANS, fontSize: 12, fontWeight: 700, color: C.green, marginBottom: 8 }}>FREE & OPEN SOURCE (the trust layer)</div>
          {["Local reverse proxy daemon", "Policy YAML engine (allow/deny rules)", "AES-256-GCM encrypted vault", "CLI interface (brew install lameduck)", "OAuth scope reduction flow", "Audit log (local)", "Single-agent configuration", "All blocking/enforcement logic"].map((item, i) => (
            <div key={i} style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.8 }}>✓ {item}</div>
          ))}
        </div>
        <div style={{ background: C.amberSoft, borderRadius: 8, padding: "14px 16px", border: `1px solid #fcd34d` }}>
          <div style={{ fontFamily: SANS, fontSize: 12, fontWeight: 700, color: C.amber, marginBottom: 8 }}>PAID (the convenience layer)</div>
          {["macOS/Windows menu bar app", "Push notifications to phone", "Browser extension (OAuth intercept)", "OAuth audit + bulk revoke tool", "Multi-agent management dashboard", "Cloud-synced audit logs", "Compliance report generation", "MCP gateway mode", "Family/team sharing", "Priority support"].map((item, i) => (
            <div key={i} style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.8 }}>⭐ {item}</div>
          ))}
        </div>
      </div>
    </Card>
  </div>
);

const RepoSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>GitHub Repository Structure</H2>
      <Body>
        Following Bitwarden's approach: separate repos for the core proxy, each client app, and the server (if you build cloud features later).
        The mono-repo approach works initially but separate repos scale better for community contributions.
      </Body>
    </div>

    <Card>
      <pre style={{
        fontFamily: MONO, fontSize: 12, lineHeight: 2, color: C.textBody,
        margin: 0, whiteSpace: "pre-wrap",
      }}>{`lameduck/
├── lameduck-core/          ← THE MAIN REPO (Rust)
│   ├── src/
│   │   ├── proxy/            ← HTTP reverse proxy (localhost:9147)
│   │   ├── policy/           ← YAML policy engine (parse, evaluate)
│   │   ├── vault/            ← AES-256-GCM token encryption
│   │   ├── oauth/            ← OAuth flow with scope reduction
│   │   ├── audit/            ← Local audit logging
│   │   └── cli/              ← CLI commands (auth, start, configure-agent)
│   ├── policies/             ← Default policy templates
│   │   ├── strict.yaml
│   │   ├── balanced.yaml     ← Default
│   │   └── permissive.yaml
│   ├── tests/
│   ├── Cargo.toml
│   ├── LICENSE               ← GPLv3 (see Licensing section)
│   ├── SECURITY.md           ← Vulnerability disclosure policy
│   └── README.md
│
├── lameduck-desktop/       ← Menu bar app (Tauri + React)
│   ├── src-tauri/            ← Rust backend wrapping core
│   └── src/                  ← React UI (dashboard, notifications)
│
├── lameduck-extension/     ← Browser extension (Chrome + Firefox)
│   ├── manifest.json
│   └── src/                  ← OAuth intercept + destructive action blocker
│
├── lameduck-docs/          ← Documentation site (Docusaurus)
│   ├── docs/
│   │   ├── getting-started.md
│   │   ├── how-it-works.md
│   │   ├── policy-reference.md
│   │   └── agents/           ← Per-agent setup guides
│   │       ├── openclaw.md
│   │       ├── mcp-servers.md
│   │       ├── n8n.md
│   │       └── custom-agents.md
│   └── blog/                 ← Security research posts
│
└── .github/
    ├── CONTRIBUTING.md
    ├── CODE_OF_CONDUCT.md
    └── workflows/            ← CI/CD, security scanning`}</pre>
    </Card>

    <Card accent={C.teal}>
      <H3 color={C.teal}>Why Rust for the Core</H3>
      <Body>
        Memory safety without a garbage collector — critical for a security tool that handles credentials. The proxy needs to be fast 
        (sub-millisecond policy evaluation), tiny (target: 5MB binary, 12MB RSS), and ship as a single static binary via Homebrew 
        with zero runtime dependencies. Rust also signals "we're serious about security" to the community — it's the language of 
        choice for security tooling in 2026.
      </Body>
    </Card>

    <Card accent={C.blue}>
      <H3 color={C.blue}>Why Tauri for the Desktop App</H3>
      <Body>
        Tauri wraps the Rust core in a native app with a webview UI. Unlike Electron (which ships a full Chromium), Tauri uses 
        the system webview — so the menu bar app is ~4MB instead of ~150MB. It can call the Rust proxy directly without IPC overhead. 
        Cross-platform: macOS, Windows, Linux from one codebase. This is the paid product that wraps the free core.
      </Body>
    </Card>
  </div>
);

const LicenseSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>Licensing Strategy</H2>
      <Body>
        The license choice is a strategic business decision, not just a legal one. It determines who can fork your code, 
        how cloud competitors can use it, and how the community perceives your intentions.
      </Body>
    </div>

    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 1fr", gap: 14 }}>
      {[
        {
          name: "GPLv3",
          verdict: "RECOMMENDED",
          color: C.green,
          bg: C.greenSoft,
          pros: ["Copyleft: anyone who modifies must share code", "Prevents closed-source forks by competitors", "Strong community signal: 'we're committed to open'", "Used by Bitwarden, Nextcloud, Wazuh"],
          cons: ["Some enterprises avoid GPL in their stack", "Can't be embedded in proprietary apps easily"],
        },
        {
          name: "Apache 2.0",
          verdict: "ALTERNATIVE",
          color: C.blue,
          bg: C.blueSoft,
          pros: ["Permissive: maximum adoption potential", "Enterprise-friendly (no copyleft fear)", "Patent grant protects users", "Used by most CNCF/Cloud Native projects"],
          cons: ["AWS/cloud vendors can fork and compete", "No requirement to share modifications", "Less 'trust signal' for security tools"],
        },
        {
          name: "BSL (Business Source)",
          verdict: "AVOID",
          color: C.red,
          bg: C.redSoft,
          pros: ["Prevents cloud competitors from hosting", "Eventually converts to open source", "Used by Hashicorp, Sentry, CockroachDB"],
          cons: ["Community backlash (see Hashicorp)", "Not technically 'open source' by OSI definition", "Trust-destroying for a SECURITY product", "Users can't verify you won't change terms"],
        },
      ].map((l, i) => (
        <Card key={i} accent={l.color}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 10 }}>
            <H3 color={l.color}>{l.name}</H3>
            <Badge color={l.color} bg={l.bg}>{l.verdict}</Badge>
          </div>
          <div style={{ marginBottom: 8 }}>
            {l.pros.map((p, j) => (
              <div key={j} style={{ fontFamily: SANS, fontSize: 12, color: C.green, lineHeight: 1.8 }}>✓ {p}</div>
            ))}
          </div>
          {l.cons.map((c, j) => (
            <div key={j} style={{ fontFamily: SANS, fontSize: 12, color: C.red, lineHeight: 1.8 }}>✗ {c}</div>
          ))}
        </Card>
      ))}
    </div>

    <Card accent={C.green}>
      <H3 color={C.green}>Recommended: GPLv3 for Core + Proprietary for Paid Apps</H3>
      <Body>
        The proxy, policy engine, and vault are GPLv3 — anyone can audit, fork, and self-host. The menu bar app (Tauri wrapper), 
        browser extension, and cloud sync service are proprietary. This is exactly Bitwarden's model: the server and all clients 
        are GPLv3, but Bitwarden Inc. owns the copyright and offers a commercial hosted version. You maintain the right to 
        dual-license because you own the copyright as the original author.
      </Body>
    </Card>
  </div>
);

const TiersSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>Monetization Tiers</H2>
      <Body>
        The open-source industry has shifted heavily toward usage-based models, but for a consumer security product, 
        flat monthly pricing is simpler and more trustworthy. People don't want to calculate how many "blocks" they'll need.
      </Body>
    </div>

    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 1fr", gap: 14 }}>
      {[
        {
          name: "Community",
          price: "Free forever",
          color: C.textBody,
          bg: C.card,
          desc: "The trust-building tier. Full security protection, zero cost.",
          features: ["CLI-only (brew install lameduck)", "1 agent + 3 service accounts", "Local proxy + policy engine", "Encrypted vault", "Local audit log", "Community forum support"],
          audience: "Technical users, security researchers, early adopters who validate your product",
        },
        {
          name: "Personal",
          price: "$5/month",
          color: C.green,
          bg: C.greenSoft,
          desc: "The conversion tier. Convenience for non-technical users.",
          features: ["Everything in Community", "macOS/Windows menu bar app", "Push notifications (via Ntfy or similar)", "Browser extension", "OAuth audit + revoke tool", "Up to 3 agents + 10 services", "Email support"],
          audience: "Non-technical consumers running OpenClaw on their MacBook. This is the primary revenue target.",
        },
        {
          name: "Pro",
          price: "$20/month",
          color: C.purple,
          bg: C.purpleSoft,
          desc: "The expansion tier. Power users and small teams.",
          features: ["Everything in Personal", "Unlimited agents + services", "MCP gateway mode", "Cloud-synced audit logs", "Compliance reports (EU AI Act)", "Family/team sharing (up to 5)", "API access for custom integrations", "Priority support + Discord"],
          audience: "Power users, freelancers, small teams, and anyone who needs compliance documentation.",
        },
      ].map((tier, i) => (
        <div key={i} style={{
          background: C.surface, borderRadius: 12, overflow: "hidden",
          border: `2px solid ${tier.color === C.textBody ? C.border : tier.color + "40"}`,
        }}>
          <div style={{ background: tier.bg, padding: "18px 20px", borderBottom: `1px solid ${C.border}` }}>
            <div style={{ fontFamily: SANS, fontSize: 12, fontWeight: 700, color: tier.color, textTransform: "uppercase", letterSpacing: 1 }}>{tier.name}</div>
            <div style={{ fontFamily: SERIF, fontSize: 28, fontWeight: 700, color: C.text, marginTop: 4 }}>{tier.price}</div>
            <div style={{ fontFamily: SANS, fontSize: 12, color: C.dim, marginTop: 4 }}>{tier.desc}</div>
          </div>
          <div style={{ padding: "16px 20px" }}>
            {tier.features.map((f, j) => (
              <div key={j} style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 2 }}>
                <span style={{ color: C.green }}>✓</span> {f}
              </div>
            ))}
            <div style={{
              marginTop: 12, padding: "10px 12px", borderRadius: 6,
              background: C.card, border: `1px solid ${C.border}`,
            }}>
              <div style={{ fontFamily: SANS, fontSize: 11, fontWeight: 600, color: C.dim, marginBottom: 2 }}>TARGET AUDIENCE</div>
              <div style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.5 }}>{tier.audience}</div>
            </div>
          </div>
        </div>
      ))}
    </div>

    <Card accent={C.amber}>
      <H3 color={C.amber}>Revenue Math</H3>
      <Body>
        If you hit 10,000 free users in 6 months (realistic for a trending security tool), and convert 10% to Personal ($5/mo): 
        that's 1,000 × $5 = $5,000 MRR. If 2% go Pro ($20/mo): 200 × $20 = $4,000 MRR. Total: $9,000/month from 10K users. 
        At 50K users with the same conversion: $45K MRR. Bitwarden hit $100M+ ARR at millions of users with similar conversion rates.
        The key insight: the free tier is marketing, not charity.
      </Body>
    </Card>
  </div>
);

const TrustSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>The Trust Playbook</H2>
      <Body>
        For a security product, trust isn't a nice-to-have — it's the product itself. You're asking people to route their 
        Google credentials through your software. Every decision should be evaluated through the lens of "does this increase 
        or decrease trust?"
      </Body>
    </div>

    {[
      {
        n: "1",
        title: "Verifiable 'No Phone Home' Guarantee",
        color: C.green,
        body: "The proxy makes zero outbound network connections except the proxied API calls to Google/Slack/GitHub. Document this explicitly. Provide a tcpdump verification command in the README. Make it a CI test that fails if any unexpected outbound connection is detected. This is your #1 trust differentiator vs. cloud-based alternatives like Composio.",
        action: "Add to README: 'Verify with: sudo tcpdump -i any -n not host googleapis.com | grep lameduck — should show zero results'",
      },
      {
        n: "2",
        title: "Commission a Cure53 Audit Before Launch",
        color: C.blue,
        body: "Bitwarden's Cure53 audit became their most-cited trust signal. Budget $20-40K for a focused audit of the proxy, vault encryption, and policy engine. Publish the full report on your website. Every security researcher who evaluates your product will look for this. Don't wait until you have revenue — this is a launch investment.",
        action: "Contact Cure53, Trail of Bits, or NCC Group for a scoped security assessment (~4-6 weeks, $20-40K)",
      },
      {
        n: "3",
        title: "Bug Bounty from Day One",
        color: C.purple,
        body: "Set up a vulnerability disclosure policy (SECURITY.md in the repo) and a bug bounty on HackerOne or Bugcrowd. Even a modest bounty ($100-$500 per valid finding) signals that you take security seriously and that you want people to find your bugs before attackers do. Every bug found and fixed publicly increases trust.",
        action: "Create SECURITY.md with responsible disclosure policy. Set up HackerOne with $100-$500 bounties.",
      },
      {
        n: "4",
        title: "Reproducible Builds",
        color: C.teal,
        body: "Users should be able to verify that the binary they downloaded from Homebrew matches the source code on GitHub. Implement reproducible builds so that anyone can compile from source and get a byte-identical binary. This eliminates the 'what if the download is backdoored?' concern entirely.",
        action: "Implement deterministic compilation in CI. Publish SHA-256 hashes and build provenance attestations (Sigstore/cosign).",
      },
      {
        n: "5",
        title: "Transparent Security Incident Response",
        color: C.amber,
        body: "When (not if) a vulnerability is found, disclose it publicly within 72 hours of patching. Write a detailed post-mortem. Bitwarden's founder said it well: developing in the open means you can't hide vulnerabilities in a corner. This accountability builds trust faster than any marketing.",
        action: "Write an incident response playbook before launch. Commit to 72-hour public disclosure post-patch.",
      },
    ].map((step, i) => (
      <Card key={i} accent={step.color}>
        <div style={{ display: "flex", gap: 14, alignItems: "flex-start" }}>
          <div style={{
            width: 32, height: 32, borderRadius: 8, flexShrink: 0,
            background: step.color + "15", border: `1.5px solid ${step.color}40`,
            display: "flex", alignItems: "center", justifyContent: "center",
            fontFamily: SANS, fontSize: 14, fontWeight: 800, color: step.color,
          }}>{step.n}</div>
          <div>
            <H3 color={step.color}>{step.title}</H3>
            <Body>{step.body}</Body>
            <div style={{
              background: step.color + "08", borderRadius: 6, padding: "10px 14px",
              border: `1px solid ${step.color}20`,
            }}>
              <div style={{ fontFamily: MONO, fontSize: 11, color: step.color, lineHeight: 1.6 }}>
                → {step.action}
              </div>
            </div>
          </div>
        </div>
      </Card>
    ))}
  </div>
);

const CommunitySection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
    <div>
      <H2>Community Building Strategy</H2>
      <Body>
        The open-source community is your distribution channel, your QA team, and your trust engine. But communities 
        don't build themselves — you need a deliberate strategy.
      </Body>
    </div>

    <Card accent={C.green}>
      <H3 color={C.green}>Launch: The Hacker News + Reddit Playbook</H3>
      <Body>
        OpenClaw got 20,000 GitHub stars in 24 hours. lameduck should ride that exact wave of fear. The launch post 
        should be framed as: "We built an open-source tool to protect your Gmail from OpenClaw" — not "we built a startup." 
        The security-research-as-marketing approach works because it provides genuine value (the research) while positioning 
        the product as the solution.
      </Body>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12, marginTop: 8 }}>
        {[
          { title: "Post 1: The Research", where: "Hacker News, r/netsec", desc: "\"We analyzed OpenClaw's OAuth flow and found it requests god-mode access. Here's what we built to fix it.\" Include tcpdump proof, architecture diagram, code walkthrough." },
          { title: "Post 2: The Tool", where: "r/selfhosted, r/privacy", desc: "\"lameduck: give your AI agent intentionally crippled credentials. brew install lameduck. 4MB binary. Zero cloud.\" Self-hosted crowd will love this." },
          { title: "Post 3: The Demo", where: "YouTube, Twitter/X", desc: "60-second video: install lameduck → connect Gmail → trigger a simulated delete → watch it get blocked in real-time. Screen recording, no narration needed." },
          { title: "Post 4: The Audit", where: "Hacker News (again)", desc: "\"We commissioned a Cure53 audit of lameduck — here's the full report.\" This is the trust-confirmation moment that converts lurkers to users." },
        ].map((post, i) => (
          <div key={i} style={{ background: C.card, borderRadius: 8, padding: "12px 14px", border: `1px solid ${C.border}` }}>
            <div style={{ fontFamily: SANS, fontSize: 13, fontWeight: 700, color: C.text }}>{post.title}</div>
            <div style={{ fontFamily: MONO, fontSize: 10, color: C.dim, marginTop: 2 }}>{post.where}</div>
            <div style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.6, marginTop: 6 }}>{post.desc}</div>
          </div>
        ))}
      </div>
    </Card>

    <Card accent={C.blue}>
      <H3 color={C.blue}>Contributor Pipeline</H3>
      <Body>
        Label issues with "good first issue" and "help wanted." Write detailed CONTRIBUTING.md with setup instructions. 
        The most valuable contributions will be agent-specific setup guides (how to configure lameduck for n8n, for Cofounder, 
        for custom Python agents). Each guide is a new keyword that ranks in Google. Each contributor becomes an advocate.
      </Body>
    </Card>

    <Card accent={C.purple}>
      <H3 color={C.purple}>Community Channels</H3>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 1fr", gap: 10, marginTop: 8 }}>
        {[
          { name: "Discord", why: "Real-time support. #general, #security-research, #setup-help, #feature-requests. Free tier users get community support here.", cost: "Free" },
          { name: "GitHub Discussions", why: "Async Q&A, feature proposals, showcase. Keeps GitHub Issues clean for actual bugs. Searchable by Google.", cost: "Free" },
          { name: "Blog (Docusaurus)", why: "Security research posts that double as SEO content. \"How OpenClaw's OAuth flow works\", \"MCP server token risks explained\", \"EU AI Act compliance for agent users\".", cost: "Free" },
        ].map((ch, i) => (
          <div key={i} style={{ background: C.card, borderRadius: 8, padding: "12px 14px", border: `1px solid ${C.border}` }}>
            <div style={{ fontFamily: SANS, fontSize: 13, fontWeight: 700, color: C.purple }}>{ch.name}</div>
            <div style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.6, marginTop: 4 }}>{ch.why}</div>
            <div style={{ marginTop: 6 }}><Badge color={C.teal} bg={C.tealSoft}>{ch.cost}</Badge></div>
          </div>
        ))}
      </div>
    </Card>
  </div>
);

const TimelineSection = () => (
  <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
    <H2>12-Week Launch Plan</H2>

    {[
      {
        week: "Weeks 1–3",
        phase: "BUILD CORE",
        color: C.blue,
        tasks: [
          "Write the Rust proxy daemon (localhost:9147, ~2,000 LOC)",
          "Implement YAML policy engine (parse, evaluate allow/deny rules)",
          "Build AES-256-GCM vault (encrypt/decrypt tokens at rest)",
          "Implement OAuth flow with scope reduction for Gmail",
          "CLI commands: lameduck auth, lameduck start, lameduck configure-agent",
          "Write tests: policy evaluation, proxy routing, vault encryption",
          "Create default policy templates (strict, balanced, permissive)",
        ],
        milestone: "brew install lameduck works. Proxy blocks a Gmail delete.",
      },
      {
        week: "Weeks 4–5",
        phase: "AGENT SUPPORT",
        color: C.teal,
        tasks: [
          "Add OpenClaw auto-configuration (detect config, patch, revoke old token)",
          "Add Google Drive + Calendar + Slack scope support",
          "Write per-agent setup guides (OpenClaw, MCP servers, n8n, custom)",
          "Build Docusaurus documentation site",
          "Set up CI/CD (GitHub Actions: build, test, release binaries)",
          "Create SECURITY.md and CONTRIBUTING.md",
        ],
        milestone: "Full agent support. Documentation site live.",
      },
      {
        week: "Weeks 6–7",
        phase: "SECURITY AUDIT",
        color: C.purple,
        tasks: [
          "Engage Cure53 or equivalent for focused security audit",
          "Set up HackerOne bug bounty program",
          "Implement reproducible builds + Sigstore attestations",
          "Internal penetration testing of all 7 bypass vectors",
          "Write the 'no phone home' verification guide",
        ],
        milestone: "Audit commissioned. Bug bounty live.",
      },
      {
        week: "Weeks 8–9",
        phase: "PAID PRODUCT",
        color: C.amber,
        tasks: [
          "Build Tauri menu bar app wrapping the Rust core",
          "Implement push notifications (via Ntfy or native APNs)",
          "Build browser extension (OAuth consent interception)",
          "Implement OAuth audit tool (scan existing grants, show risks)",
          "Set up Stripe billing ($5/mo Personal, $20/mo Pro)",
          "Build landing page (lameduck.dev)",
        ],
        milestone: "Paid app works end-to-end. Stripe billing connected.",
      },
      {
        week: "Weeks 10–11",
        phase: "LAUNCH PREP",
        color: C.green,
        tasks: [
          "Record 60-second demo video (install → block → notification)",
          "Write launch blog post ('We analyzed OpenClaw's OAuth and built this')",
          "Prepare Hacker News submission + Reddit posts",
          "Publish security audit results (if completed)",
          "Set up Discord community server",
          "Reach out to security researchers for early feedback",
          "Beta test with 50 users from the OpenClaw community",
        ],
        milestone: "50 beta users confirmed. All launch content ready.",
      },
      {
        week: "Week 12",
        phase: "🚀 LAUNCH",
        color: C.red,
        tasks: [
          "Monday: Publish blog post + GitHub repo",
          "Tuesday: Submit to Hacker News",
          "Wednesday: Post to r/netsec, r/selfhosted, r/privacy",
          "Thursday: Post demo video to X/Twitter + YouTube",
          "Friday: Monitor, respond to issues, ship hotfixes",
          "Weekend: Write post-mortem on launch metrics",
        ],
        milestone: "Goal: 1,000 GitHub stars + 500 installs in first week.",
      },
    ].map((phase, i) => (
      <Card key={i} accent={phase.color}>
        <div style={{ display: "flex", gap: 14, alignItems: "flex-start" }}>
          <div style={{
            padding: "6px 10px", borderRadius: 6,
            background: phase.color + "12", border: `1px solid ${phase.color}30`,
            fontFamily: MONO, fontSize: 10, fontWeight: 700, color: phase.color,
            whiteSpace: "nowrap", flexShrink: 0,
          }}>{phase.week}</div>
          <div style={{ flex: 1 }}>
            <div style={{ fontFamily: SANS, fontSize: 14, fontWeight: 700, color: phase.color, marginBottom: 6 }}>{phase.phase}</div>
            {phase.tasks.map((t, j) => (
              <div key={j} style={{ fontFamily: SANS, fontSize: 12, color: C.textBody, lineHeight: 1.9 }}>
                <span style={{ color: C.dim }}>○</span> {t}
              </div>
            ))}
            <div style={{
              marginTop: 8, padding: "8px 12px", borderRadius: 6,
              background: phase.color + "08", border: `1px solid ${phase.color}15`,
            }}>
              <span style={{ fontFamily: SANS, fontSize: 11, fontWeight: 700, color: phase.color }}>MILESTONE: </span>
              <span style={{ fontFamily: SANS, fontSize: 11, color: C.textBody }}>{phase.milestone}</span>
            </div>
          </div>
        </div>
      </Card>
    ))}
  </div>
);

const RENDERERS = {
  model: ModelSection,
  repo: RepoSection,
  license: LicenseSection,
  tiers: TiersSection,
  trust: TrustSection,
  community: CommunitySection,
  timeline: TimelineSection,
};

export default function lameduckOSSPlaybook() {
  const [active, setActive] = useState("model");
  const Renderer = RENDERERS[active];

  return (
    <div style={{ width: "100%", height: "100vh", background: C.bg, display: "flex", overflow: "hidden" }}>
      {/* Sidebar */}
      <div style={{
        width: 220, flexShrink: 0, borderRight: `1px solid ${C.border}`,
        display: "flex", flexDirection: "column", background: C.surface,
      }}>
        <div style={{ padding: "20px 18px 16px", borderBottom: `1px solid ${C.border}` }}>
          <div style={{ fontFamily: SERIF, fontSize: 18, fontWeight: 700, color: C.text }}>lameduck 🦆</div>
          <div style={{ fontFamily: SANS, fontSize: 11, color: C.dim, marginTop: 2 }}>Open Source Playbook</div>
        </div>
        <div style={{ padding: "8px 10px", flex: 1, overflow: "auto" }}>
          {sections.map(s => (
            <button key={s.id} onClick={() => setActive(s.id)} style={{
              display: "flex", gap: 10, alignItems: "center", width: "100%",
              padding: "10px 12px", borderRadius: 8, border: "none",
              background: active === s.id ? C.greenSoft : "transparent",
              cursor: "pointer", textAlign: "left",
              transition: "all 0.2s",
            }}>
              <span style={{ fontSize: 14 }}>{s.icon}</span>
              <span style={{
                fontFamily: SANS, fontSize: 13, fontWeight: active === s.id ? 700 : 500,
                color: active === s.id ? C.green : C.textBody,
              }}>{s.label}</span>
            </button>
          ))}
        </div>
      </div>

      {/* Content */}
      <div style={{ flex: 1, overflow: "auto", padding: "28px 32px" }}>
        <Renderer />
      </div>

      <style>{`
        * { box-sizing: border-box; margin: 0 }
        button:hover { filter: brightness(0.97) }
        ::-webkit-scrollbar { width: 5px }
        ::-webkit-scrollbar-track { background: transparent }
        ::-webkit-scrollbar-thumb { background: ${C.border}; border-radius: 3px }
      `}</style>
    </div>
  );
}
