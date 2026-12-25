// Bundle the design example separately so no sample data enters the Windows app.
const fs = require("node:fs");
const path = require("node:path");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const lucide = require("lucide-react");

const read = (file, encoding = "utf8") =>
  fs.readFileSync(path.resolve(__dirname, file), encoding);
const names = [
  "Activity",
  "AlertTriangle",
  "ArrowDownToLine",
  "ArrowLeftRight",
  "Binary",
  "CheckCheck",
  "ChevronRight",
  "CircleAlert",
  "CircuitBoard",
  "Clock3",
  "Cpu",
  "Eye",
  "FileText",
  "Globe",
  "Info",
  "Layers3",
  "LayoutGrid",
  "MemoryStick",
  "Pause",
  "Play",
  "RotateCcw",
  "ShieldCheck",
  "SlidersHorizontal",
  "Timer",
  "Zap",
];
const icons = {};
for (const name of names) {
  icons[name] = renderToStaticMarkup(
    React.createElement(lucide[name], {
      size: 20,
      strokeWidth: 1.75,
      "aria-hidden": true,
    }),
  );
}
const html = read("index.html")
  .replace(
    "/* STYLES */",
    () => read("../hybrid.css") + "\n" + read("layout.css"),
  )
  .replace(
    "LOGO_DATA",
    "data:image/svg+xml;base64," +
      read("../public/branding/RAMzes.svg", "base64"),
  )
  .replace("LICENSE_TEXT", () => read("../node_modules/lucide-react/LICENSE"))
  .replace(
    "/* DEMO */",
    () => "const icons = " + JSON.stringify(icons) + ";\n" + read("demo.js"),
  );

const out = path.resolve(__dirname, "../../dist/RAMzes-Boot-Hybrid.html");
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, html);
console.log(out);
