// Issues a Pro key by hand (gifts, refunds re-issued, testers).
//   DESKFUR_SIGNING_KEY=... node tools/license/issue.mjs buyer@example.com
import { issue } from "./license.mjs";

const key = process.env.DESKFUR_SIGNING_KEY;
const buyer = process.argv[2];
if (!key || !buyer) {
  console.error("usage: DESKFUR_SIGNING_KEY=... node tools/license/issue.mjs <email or order id>");
  process.exit(2);
}
console.log(issue(key, buyer));
