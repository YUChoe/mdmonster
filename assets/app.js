(function () {
  "use strict";
  var root = document.documentElement;
  var content = document.getElementById("content");
  var media = window.matchMedia("(prefers-color-scheme: dark)");
  var ipcToken = root.dataset.ipcToken;
  delete root.dataset.ipcToken;

  function send(msg) {
    if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(ipcToken + ":" + msg);
  }

  var notice = document.getElementById("update-notice");
  if (notice) {
    var version = document.getElementById("update-version");
    var tag;
    window.addEventListener("mdmonster-update", function (event) {
      if (event.detail === tag) return;
      tag = event.detail;
      notice.hidden = false;
      version.textContent = tag;
    });
    document.getElementById("btn-open-releases").onclick = function () { send("open-releases"); };
    document.getElementById("btn-dismiss-update").onclick = function () {
      send("dismiss-update:" + tag);
      notice.hidden = true;
    };
    send("update-ready");
  }

  function isDark(theme) {
    return theme === "dark" || (theme === "auto" && media.matches);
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
  root.style.setProperty("--md-font-size", root.dataset.fontSize + "px");
  root.style.setProperty("--md-line-height", root.dataset.lineHeight);
  root.style.setProperty("--md-body-font", root.dataset.bodyFont);
  root.style.setProperty("--md-code-font", root.dataset.codeFont);
  applyTheme(theme);

  // 새 문서는 맨 위로 스크롤 초기화, 라이브 리로드는 브라우저가 이전 위치를 복원한다.
  if (root.getAttribute("data-scroll-reset") === "1") {
    if (window.history) history.scrollRestoration = "manual";
    window.scrollTo(0, 0);
  } else if (window.history) {
    history.scrollRestoration = "auto";
  }

  content.querySelectorAll("table").forEach(function (table) {
    var scroller = document.createElement("div");
    scroller.className = "table-scroll";
    table.replaceWith(scroller);
    scroller.appendChild(table);
  });

  // The sandboxed renderer receives source and returns SVG for image display.
  var diagrams = Array.from(content.querySelectorAll("pre > code.language-mermaid"), function (code) {
    return { code: code.parentElement, source: code.textContent, image: null };
  });
  var frame;
  var frameReady = false;
  var diagramRevision = 0;
  var lastDiagramDark;

  function updateDiagrams() {
    var dark = isDark(theme);
    if (!frameReady || dark === lastDiagramDark) return;
    lastDiagramDark = dark;
    frame.contentWindow.postMessage({
      revision: ++diagramRevision,
      dark: dark,
      sources: diagrams.map(function (diagram) { return diagram.source; }),
    }, "*");
  }

  if (diagrams.length) {
    frame = document.createElement("iframe");
    frame.className = "mermaid-frame";
    frame.title = "Mermaid renderer";
    frame.setAttribute("sandbox", "allow-scripts");
    frame.setAttribute("aria-hidden", "true");
    frame.tabIndex = -1;
    frame.onload = function () {
      frameReady = true;
      lastDiagramDark = undefined;
      updateDiagrams();
    };
    window.addEventListener("message", function (event) {
      if (event.source !== frame.contentWindow || event.origin !== "null") return;
      var result = event.data;
      if (!result || result.revision !== diagramRevision ||
          !Array.isArray(result.images) || result.images.length !== diagrams.length) return;
      diagrams.forEach(function (diagram, index) {
        var image = result.images[index];
        if (!image || typeof image.svg !== "string") {
          if (diagram.image) diagram.image.replaceWith(diagram.code);
          diagram.image = null;
          return;
        }
        if (!diagram.image) {
          diagram.image = document.createElement("img");
          diagram.image.className = "mermaid";
          diagram.image.alt = "Mermaid diagram";
          diagram.code.replaceWith(diagram.image);
        }
        if (Number.isFinite(image.width) && image.width > 0) diagram.image.width = Math.ceil(image.width);
        else diagram.image.removeAttribute("width");
        diagram.image.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(image.svg);
      });
    });
    frame.src = "mermaid.html";
    document.body.appendChild(frame);
  }

  media.addEventListener("change", function () {
    if (theme === "auto") {
      applyTheme(theme);
      updateDiagrams();
    }
  });

  // KaTeX 수식 렌더링: display 코드블록 + inline/display span
  if (window.katex) {
    content.querySelectorAll("pre > code.language-math").forEach(function (code) {
      var div = document.createElement("div");
      code.parentElement.replaceWith(div);
      try {
        katex.render(code.textContent, div, { displayMode: true, throwOnError: false });
      } catch (e) {
        div.textContent = code.textContent;
      }
    });
    content.querySelectorAll("span[data-math-style]").forEach(function (span) {
      var display = span.getAttribute("data-math-style") === "display";
      var target = span;
      if (display) {
        target = document.createElement("div");
        span.replaceWith(target);
      }
      try {
        katex.render(span.textContent, target, { displayMode: display, throwOnError: false });
      } catch (e) {
        target.textContent = span.textContent;
      }
    });
  }

  // 나머지 코드 블록 구문 강조 (mermaid, math 제외)
  if (window.hljs) {
    content
      .querySelectorAll("pre code:not(.language-mermaid):not(.language-math)")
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
      updateDiagrams();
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

  // Ctrl +/-/0 확대·축소 단축키 (0은 기본 크기로 리셋)
  document.addEventListener("keydown", function (e) {
    if (!e.ctrlKey) return;
    if (e.key === "o" || e.key === "O") { e.preventDefault(); send("open"); }
    else if (e.key === "+" || e.key === "=") { e.preventDefault(); setFs(fs + 1); }
    else if (e.key === "-") { e.preventDefault(); setFs(fs - 1); }
    else if (e.key === "0") { e.preventDefault(); setFs(16); }
  });

  // 폰트 설정 패널
  var panel = document.getElementById("font-panel");
  var btnPanel = document.getElementById("btn-font-panel");
  if (btnPanel && panel)
    btnPanel.onclick = function () { panel.hidden = !panel.hidden; };

  function currentVar(name) {
    return getComputedStyle(root).getPropertyValue(name).trim();
  }

  // 본문/코드 글꼴: 빈 값이면 변수 제거하여 스타일시트 기본값으로 폴백
  function bindFontSelect(id, varName, cmd) {
    var sel = document.getElementById(id);
    if (!sel) return;
    var cur = currentVar(varName);
    for (var i = 0; i < sel.options.length; i++) {
      if (sel.options[i].value === cur) { sel.selectedIndex = i; break; }
    }
    sel.onchange = function () {
      var v = sel.value;
      if (v) root.style.setProperty(varName, v);
      else root.style.removeProperty(varName);
      send(cmd + ":" + v);
    };
  }
  bindFontSelect("sel-body", "--md-body-font", "bodyfont");
  bindFontSelect("sel-code", "--md-code-font", "codefont");

  // 행간 조절 (1.0 ~ 2.4, 0.1 단위)
  var lh = parseFloat(currentVar("--md-line-height")) || 1.6;
  var lhVal = document.getElementById("lh-val");
  function setLh(v) {
    lh = Math.min(2.4, Math.max(1.0, Math.round(v * 10) / 10));
    root.style.setProperty("--md-line-height", lh);
    if (lhVal) lhVal.textContent = lh.toFixed(1);
    send("lineheight:" + lh);
  }
  if (lhVal) lhVal.textContent = lh.toFixed(1);
  var lhDec = document.getElementById("btn-lh-dec");
  if (lhDec) lhDec.onclick = function () { setLh(lh - 0.1); };
  var lhInc = document.getElementById("btn-lh-inc");
  if (lhInc) lhInc.onclick = function () { setLh(lh + 0.1); };

  // 목차(TOC): 본문 제목 수집 → 목록 생성, 클릭 시 해당 위치로 스크롤
  var tocList = document.getElementById("toc-list");
  var headings = content.querySelectorAll("h1, h2, h3, h4, h5, h6");
  content.addEventListener("click", function (event) {
    var link = event.target.closest("a[href]");
    if (!link) return;
    var href = link.getAttribute("href");
    if (!href.startsWith("#")) {
      event.preventDefault();
      return;
    }
    var id;
    try { id = decodeURIComponent(href.substring(1)); } catch (e) { return; }
    var heading = document.getElementById("md-heading-" + id);
    if (heading && content.contains(heading)) {
      event.preventDefault();
      window.location.hash = heading.id;
    }
  });
  headings.forEach(function (h) {
    if (!h.id) return; // comrak가 id를 부여하지 못한 제목은 건너뜀
    var level = parseInt(h.tagName.substring(1), 10);
    var li = document.createElement("li");
    var a = document.createElement("a");
    a.textContent = h.textContent;
    a.href = "#" + h.id;
    a.style.paddingLeft = 6 + (level - 1) * 12 + "px";
    a.onclick = function (e) {
      e.preventDefault();
      h.scrollIntoView({ behavior: "smooth", block: "start" });
    };
    li.appendChild(a);
    if (tocList) tocList.appendChild(li);
  });

  var tocPanel = document.getElementById("toc-panel");
  var btnToc = document.getElementById("btn-toc");
  if (btnToc && tocPanel)
    btnToc.onclick = function () {
      var show = tocPanel.hidden;
      tocPanel.hidden = !show;
      document.body.classList.toggle("toc-open", show);
    };
})();
