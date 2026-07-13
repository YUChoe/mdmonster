(function () {
  "use strict";
  var root = document.documentElement;

  function send(msg) {
    if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(msg);
  }

  function systemDark() {
    return window.matchMedia("(prefers-color-scheme: dark)").matches;
  }

  function isDark(theme) {
    return theme === "dark" || (theme === "auto" && systemDark());
  }

  function setDisabled(id, v) {
    var el = document.getElementById(id);
    if (el) el.disabled = v;
  }

  function applyTheme(theme) {
    var dark = isDark(theme);
    setDisabled("md-dark", !dark);
    setDisabled("md-light", dark);
    setDisabled("hljs-dark", !dark);
    setDisabled("hljs-light", dark);
    root.setAttribute("data-theme", theme);
    root.style.colorScheme = dark ? "dark" : "light";
  }

  var theme = root.getAttribute("data-theme") || "auto";
  applyTheme(theme);

  // ```mermaid 코드 블록을 div.mermaid 로 변환
  document.querySelectorAll("pre > code.language-mermaid").forEach(function (code) {
    var div = document.createElement("div");
    div.className = "mermaid";
    div.textContent = code.textContent;
    code.parentElement.replaceWith(div);
  });

  if (window.mermaid) {
    try {
      mermaid.initialize({
        startOnLoad: false,
        theme: isDark(theme) ? "dark" : "default",
        securityLevel: "strict",
      });
      mermaid.run();
    } catch (e) {
      console.error(e);
    }
  }

  // 나머지 코드 블록 구문 강조 (mermaid 제외)
  if (window.hljs) {
    document
      .querySelectorAll("pre code:not(.language-mermaid)")
      .forEach(function (el) {
        try {
          hljs.highlightElement(el);
        } catch (e) {}
      });
  }

  var btnOpen = document.getElementById("btn-open");
  if (btnOpen) btnOpen.onclick = function () { send("open"); };

  var btnTheme = document.getElementById("btn-theme");
  if (btnTheme)
    btnTheme.onclick = function () {
      theme = theme === "light" ? "dark" : theme === "dark" ? "auto" : "light";
      applyTheme(theme);
      send("theme:" + theme);
    };

  var fs = parseInt(getComputedStyle(root).getPropertyValue("--md-font-size"), 10) || 16;
  function setFs(v) {
    fs = Math.min(32, Math.max(10, v));
    root.style.setProperty("--md-font-size", fs + "px");
    send("fontsize:" + fs);
  }
  var dec = document.getElementById("btn-font-dec");
  if (dec) dec.onclick = function () { setFs(fs - 1); };
  var inc = document.getElementById("btn-font-inc");
  if (inc) inc.onclick = function () { setFs(fs + 1); };
})();
