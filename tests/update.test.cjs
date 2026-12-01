const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const script = fs.readFileSync(path.join(__dirname, "../assets/app.js"), "utf8");
const template = fs.readFileSync(path.join(__dirname, "../assets/index.html"), "utf8");

test("the same update controls work before opening a document and after navigation", () => {
  assert.match(template, /<aside id="update-notice"[^>]+hidden>/);
  assert.ok(template.indexOf('id="update-notice"') < template.indexOf('id="content"'));

  function page(markdown = "") {
    const events = {};
    const ipc = [];
    const controls = {
      "update-notice": { hidden: true },
      "update-version": {
        set innerHTML(_) { assert.fail("release tags must be assigned as text"); },
      },
      "btn-open": {},
      "btn-open-releases": {},
      "btn-dismiss-update": {},
      "content": {
        innerHTML: markdown,
        querySelectorAll: () => [],
        addEventListener() {},
      },
    };
    vm.runInNewContext(script, {
      window: {
        matchMedia: () => ({ matches: false, addEventListener() {} }),
        ipc: { postMessage(message) { ipc.push(message); } },
        addEventListener(type, listener) { events[type] = listener; },
      },
      document: {
        documentElement: {
          dataset: { ipcToken: "app-token" },
          style: { setProperty() {} },
          getAttribute: () => null,
          setAttribute() {},
        },
        getElementById: (id) => controls[id],
        addEventListener() {},
      },
      getComputedStyle: () => ({ getPropertyValue: () => "" }),
    });
    const deliverUpdate = (detail) => events["mdmonster-update"]({ detail });
    return { controls, ipc, deliverUpdate };
  }

  const tag = "v1.2.3";
  const empty = page();
  assert.equal(empty.controls["update-notice"].hidden, true);
  empty.deliverUpdate(tag);
  assert.equal(empty.controls["update-notice"].hidden, false);
  assert.equal(empty.controls["update-version"].textContent, tag);
  assert.deepEqual(empty.ipc, ["app-token:update-ready"]);
  empty.controls["btn-open"].onclick();
  assert.equal(empty.ipc.at(-1), "app-token:open");

  const opened = page("<p>A document</p>");
  opened.deliverUpdate(tag);
  opened.controls["btn-open-releases"].onclick();
  opened.controls["btn-dismiss-update"].onclick();
  opened.deliverUpdate(tag);
  assert.equal(opened.controls["update-notice"].hidden, true);
  assert.deepEqual(opened.ipc, [
    "app-token:update-ready",
    "app-token:open-releases",
    "app-token:dismiss-update:v1.2.3",
  ]);
  assert.equal(opened.controls.content.innerHTML, "<p>A document</p>");
  const text = '<img src="invalid">';
  opened.deliverUpdate(text);
  assert.equal(opened.controls["update-version"].textContent, text);
  assert.equal(opened.controls["update-notice"].hidden, false);
});
