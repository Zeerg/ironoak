const first = { static: true };
const later = { name: "node", static: false };
const nested = { options: { static: true } };
const expression = { static: enabled ? primary : fallback };
const call = { static: choose(enabled, fallback) };
const array = { static: [true, false, enabled] };
const leadingSpread = { ...base, static: true };
const trailingSpread = { static: false, ...base };
const bothSpreads = { ...before, static: enabled, ...after };
function build() { return { static: true }; }
consume({ static: false }, config);
const arrow = () => ({ static: true });
const template = `${{ static: true }}`;
export default { static: true, value: count + 1 };
const nullish = { static: enabled ?? fallback };
const assignment = { static: target = enabled };
const unary = { static: !enabled };
const arithmetic = { static: count + 1 * scale };
const method = { static() { return true; } };
class StaticControl { static enabled: boolean = true; }
