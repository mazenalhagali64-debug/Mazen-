import { routeIntent } from "./router.mjs";

const input = process.argv.slice(2).join(" ");
if (!input) {
  console.error('Usage: node src/cli.mjs "افتح بلور الشوفير"');
  process.exitCode = 2;
} else {
  console.log(JSON.stringify(routeIntent(input), null, 2));
}
