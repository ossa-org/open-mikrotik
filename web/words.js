/** How speeds, amounts and times are written. */

import { say } from "./kit.js";

/** The language of the page, with the region of the browser when it speaks the same one. The region decides between 22:00 and 10 PM. */
const language = () => {
  const spoken = document.documentElement.lang || "en";
  return navigator.language.split("-")[0] === spoken ? navigator.language : spoken;
};

const number = (value, digits) => value.toLocaleString(language(), { maximumFractionDigits: digits });

const rounded = (value) => number(value, value < 10 ? 1 : 0);

export const percent = (value) => `${number(value, 0)}%`;

/** Bits in a second as a number and its unit. */
export const speed = (bits) => (bits >= 1e9 ? [rounded(bits / 1e9), "Gb/s"] : [rounded(bits / 1e6), "Mb/s"]);

export const speedText = (bits) => speed(bits).join(" ");

/** Bytes as a number and its unit. */
export const amount = (bytes) => (bytes >= 1e12 ? [rounded(bytes / 1e12), "TB"] : [rounded(bytes / 1e9), "GB"]);

const write = (date, options) => new Intl.DateTimeFormat(language(), options).format(date);

/** A moment on the axis of a graph. The shorter the graph, the finer it is. */
export function moment(secondsAgo, seconds) {
  const date = new Date(Date.now() - secondsAgo * 1000);
  if (seconds > 10 * 86_400) {
    return write(date, { day: "numeric", month: "short" });
  }
  if (seconds > 2 * 86_400) {
    return write(date, { weekday: "long" });
  }
  const time = write(date, { hour: "numeric", minute: "2-digit" });
  return date.getDate() === new Date().getDate() ? time : say("yesterday {time}", { time });
}

/** The name on the box: ether2 is the second port. A name that a person gave stays. */
export function portName({ name, isInternet }) {
  const ether = /^ether(\d+)$/.exec(name);
  return isInternet ? say("Internet") : ether ? say("Port {number}", { number: ether[1] }) : name;
}
