let passports = require("./prod/passport.json");
let jobs = require("./prod/job.json");

passports = Array(20).fill(passports).flat();
jobs = Array(20).fill(jobs).flat();

const native = require("./native/index.js");

console.time("timeTaken");

let res = native.computeMatches(JSON.stringify(jobs), JSON.stringify(passports))

res = JSON.parse(res)
console.log("total matched count : ", res?.total_matched)

// console.log(native);

console.timeEnd("timeTaken");