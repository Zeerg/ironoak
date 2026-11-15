// Parse fixtures with a pinned TypeScript compiler without executing them.
const fs = require("node:fs");
const path = require("node:path");
const ts = require(path.resolve("target/package/lib/typescript.js"));

let failed = false;
for (const file of process.argv.slice(2)) {
  const source = fs.readFileSync(file, "utf8");
  const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  for (const diagnostic of tree.parseDiagnostics) {
    const point = tree.getLineAndCharacterOfPosition(diagnostic.start || 0);
    console.error(`${file}:${point.line + 1}:${point.character + 1}: ${ts.flattenDiagnosticMessageText(diagnostic.messageText, " ")}`);
    failed = true;
  }
}
if (failed) process.exitCode = 1;
else console.log(`TypeScript ${ts.version}: ${process.argv.length - 2} files parsed without syntax errors.`);
