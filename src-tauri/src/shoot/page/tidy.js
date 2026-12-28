// Takes away what does not belong in a film. Says what it did.
(() => {
  if (window.__tidy) return;
  const CHATS = [
    "#intercom-container,#intercom-frame,.intercom-lightweight-app,[id*=intercom-launcher],[class*=intercom-launcher]", "#drift-widget,#drift-frame-controller,.drift-frame-controller,#drift-frame-chat",
    "#crisp-chatbox,.crisp-client,#hubspot-messages-iframe-container,#tawkchat-container,[id^=tawk],#webWidget,iframe#launcher,.zEWidget-launcher", "#fc_frame,#freshworks-container,.fb_dialog,#beacon-container,#tidio-chat,#gorgias-chat-container,#olark-wrapper,#chat-widget-container",
    "[class*='chat-widget' i],[id*='chat-widget' i],[class*='chatbot' i][style*='fixed'],iframe[title*='chat' i]", ".grecaptcha-badge",
  ].join(",");
  const style = document.createElement("style");
  style.textContent = `*{scrollbar-width:none!important}*::-webkit-scrollbar{display:none!important}*:focus,*:focus-visible{outline:none!important}*{caret-animation:manual!important}html.tc-dark *{caret-color:transparent!important}${CHATS}{display:none!important}.tc-away{display:none!important}`;
  const put = () => { if (!style.isConnected) (document.head || document.documentElement)?.append(style); };
  put();
  const ABOUT = /cookie|consent|gdpr|datenschutz|traceurs|donn[ée]es personnelles|privacy (choices|settings|preferences)|tracking/i;
  // The most private answer, in the languages most sites speak.
  const NO = [
    /^(reject|decline|deny|refuse|disagree)( all| cookies| all cookies| optional| non-?essential| optional cookies| additional cookies)?$/i, /^(only|use|accept|allow)?( only)?( the)? ?(strictly )?(necessary|essential|required)( cookies)?( only)?$/i,
    /^(continue|proceed) without (accepting|agreeing|consent)/i, /^no,? thanks$/i, /^(alle |alles )?ablehnen$/i, /^nur (notwendige|erforderliche|essenzielle)/i, /^(tout |tous )?refuser( tout)?$/i, /^continuer sans accepter/i, /^rechazar( todo| todas)?$/i, /^rifiuta( tutto| tutti)?$/i, /^(rejeitar|recusar)( tudo| todos)?$/i, /^(alles )?weigeren$/i,
  ];
  const deep = (of, out = []) => { for (const e of of.querySelectorAll("*")) { out.push(e); if (e.shadowRoot) deep(e.shadowRoot, out); } return out; };
  const said = (e) => (e.innerText || e.value || e.getAttribute("aria-label") || "").replace(/[\s→›×]+/g, " ").trim();
  const floats = (e) => /^(fixed|sticky|absolute)$/.test(getComputedStyle(e).position) || e.localName === "dialog";
  const own = (e) => `${e.id} ${typeof e.className === "string" ? e.className : ""} ${e.getAttribute("aria-label") || ""} ${e.title || ""} ${e.src || ""}`;
  new MutationObserver((all) => { if (all.some((m) => m.addedNodes.length)) window.__tidy.fresh = true; }).observe(document, { subtree: true, childList: true });
  window.__tidy = {
    // Something came to the page since the last look.
    fresh: true,
    run() {
      put();
      this.fresh = false;
      const done = [], all = deep(document);
      const shown = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && e.getBoundingClientRect().height > 20;
      for (const e of all) {
        if (!e.isConnected || !floats(e) || !shown(e)) continue;
        const r = e.getBoundingClientRect(), text = e.localName === "iframe" ? "" : e.innerText || (e.shadowRoot?.textContent ?? "");
        if (!(ABOUT.test(own(e)) || (ABOUT.test(text) && text.length < 4000)) || r.width < 120) continue;
        const buttons = deep(e.shadowRoot || e).filter((b) => b.matches("button,a,[role=button],input[type=button],input[type=submit]"));
        if (e.localName !== "iframe" && !buttons.length) continue;
        const no = buttons.find((b) => shown(b) && NO.some((n) => n.test(said(b))));
        if (no) { done.push(`Cookies: ${said(no)}`); no.click(); } else { done.push("Cookies: hidden, nothing accepted"); e.classList.add("tc-away"); e.style.setProperty("display", "none", "important"); }
        for (const x of [document.documentElement, document.body]) if (x && getComputedStyle(x).overflowY === "hidden") x.style.setProperty("overflow", "auto", "important");
      }
      return done;
    },
    // The line in a text field blinks on our clock.
    caret(on) { document.documentElement.classList.toggle("tc-dark", !on); },
  };
})();
