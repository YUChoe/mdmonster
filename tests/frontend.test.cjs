const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const script = fs.readFileSync(path.join(__dirname, "../assets/app.js"), "utf8");

test("all Mermaid diagrams follow effective theme changes and reject stale renders", () => {
  const sources = ["flowchart LR\nA --> B", "sequenceDiagram\nAlice->>Bob: Hello"];
  const buttons = { "btn-theme": {} };
  const replacements = [];
  const posts = [];
  const ipc = [];
  const events = {};
  const media = {
    matches: false,
    addEventListener(type, listener) { this[type] = listener; },
  };
  const frameWindow = { postMessage(job) { posts.push(job); } };
  const frame = { contentWindow: frameWindow, setAttribute() {} };
  const root = {
    dataset: { fontSize: "16", lineHeight: "1.6", bodyFont: "", codeFont: "", ipcToken: "app-token" },
    getAttribute(name) { return name === "data-theme" ? "auto" : null; },
    setAttribute() {},
    style: { setProperty() {} },
  };
  const content = {
    addEventListener() {},
    querySelectorAll(selector) {
      if (selector !== "pre > code.language-mermaid") return [];
      return sources.map((source) => ({
        textContent: source,
        parentElement: { replaceWith(image) { replacements.push(image); } },
      }));
    },
  };
  vm.runInNewContext(script, {
    window: {
      matchMedia: () => media,
      ipc: { postMessage(message) { ipc.push(message); } },
      addEventListener(type, listener) { events[type] = listener; },
    },
    document: {
      documentElement: root,
      getElementById: (id) => id === "content" ? content : buttons[id],
      createElement(tag) { return tag === "iframe" ? frame : {}; },
      body: { appendChild() {} },
      addEventListener() {},
    },
    getComputedStyle: () => ({ getPropertyValue: () => "" }),
  });

  const reply = (job, label) => {
    const images = sources.map((_, index) => ({
      svg: '<svg xmlns="http://www.w3.org/2000/svg"><title>' + label + index + "</title></svg>",
      width: 100,
    }));
    events.message({ source: frameWindow, origin: "null", data: { revision: job.revision, images } });
  };
  const rendered = () => replacements.map((image) => decodeURIComponent(image.src));

  frame.onload();
  assert.deepEqual(Array.from(posts.at(-1).sources), sources);
  assert.equal(posts.at(-1).dark, false);
  reply(posts.at(-1), "light");
  assert.equal(replacements.length, 2);
  assert.match(rendered()[0], /light0/);

  // The OS switches to dark while the app follows it.
  media.matches = true;
  media.change();
  const autoDark = posts.at(-1);
  assert.equal(autoDark.dark, true);

  buttons["btn-theme"].onclick(); // Explicit light.
  buttons["btn-theme"].onclick(); // Explicit dark.
  buttons["btn-theme"].onclick(); // Auto preserves the effective dark theme.
  assert.equal(posts.length, 4);
  assert.deepEqual(ipc, ["app-token:theme:light", "app-token:theme:dark", "app-token:theme:auto"]);

  reply(posts.at(-1), "dark");
  reply(autoDark, "stale");
  assert.match(rendered()[0], /dark0/);
  assert.match(rendered()[1], /dark1/);
  assert.equal(replacements.length, 2);

  media.matches = false;
  media.change();
  assert.equal(posts.at(-1).dark, false);
  assert.deepEqual(Array.from(posts.at(-1).sources), sources);
  reply(posts.at(-1), "light");
  assert.match(rendered()[0], /light0/);
  assert.match(rendered()[1], /light1/);
});
