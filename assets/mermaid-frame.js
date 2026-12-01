(function () {
  "use strict";

  var container = document.getElementById("render");
  var pending;
  var rendering = false;

  window.addEventListener("message", async function (event) {
    if (event.source !== window.parent || window.parent === window || !window.mermaid) return;
    pending = event.data;
    if (rendering) return;
    rendering = true;
    try {
      while (pending) {
        var job = pending;
        pending = null;
        mermaid.initialize({
          startOnLoad: false,
          theme: job.dark ? "dark" : "default",
          securityLevel: "strict",
          htmlLabels: false,
          secure: mermaid.mermaidAPI.defaultConfig.secure.concat(["theme", "themeVariables", "htmlLabels"]),
        });
        var images = [];
        for (var index = 0; index < job.sources.length && !pending; index++) {
          try {
            var result = await mermaid.render("diagram-" + job.revision + "-" + index, job.sources[index], container);
            var svg = new DOMParser().parseFromString(result.svg, "image/svg+xml").documentElement;
            var viewBox = svg.getAttribute("viewBox");
            var width = viewBox ? Number(viewBox.trim().split(/[\s,]+/)[2]) : 0;
            images.push({ svg: result.svg, width: width });
          } catch (e) {
            images.push(null);
          } finally {
            container.replaceChildren();
          }
        }
        if (!pending) window.parent.postMessage({ revision: job.revision, images: images }, "*");
      }
    } finally {
      rendering = false;
    }
  });
})();
