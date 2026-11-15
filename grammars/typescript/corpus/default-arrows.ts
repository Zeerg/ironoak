const single = (index = 0) => index;
const multiple = (left = 0, right = 1) => left + right;
const later = (left, right = 1) => left + right;
const typed = (left: number, right = 1) => left + right;
const nested = (value = ready ? 1 : 2) => value;
const grouped = (value = 0);
const member = (obj.index = 0);
const indexed = (items[0] = 1);
const compound = (value += 1);
