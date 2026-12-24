// Expose the same promise interface as Wails to the existing React client.
(() => {
  let seq = 0;
  const pending = new Map();
  function call(method, ...args) {
    return new Promise((resolve, reject) => {
      const id = ++seq;
      pending.set(id, { resolve, reject });
      window.ipc.postMessage(JSON.stringify({ id, method, args }));
    });
  }
  window.ramzesReply = (id, ok, data) => {
    const p = pending.get(id);
    if (!p) return;
    pending.delete(id);
    if (ok) p.resolve(data);
    else p.reject(data);
  };
  const App = {};
  for (const name of [
    "State",
    "Start",
    "Stop",
    "Modules",
    "History",
    "Load",
    "Export",
  ]) {
    App[name] = (...args) => call(name, ...args);
  }
  window.go = { main: { App } };
  window.runtime = { BrowserOpenURL: (url) => call("Open", url) };
})();
