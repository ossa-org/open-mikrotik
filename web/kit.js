/** What every page of this plugin is made with: words, elements, requests and icons. */

let words = {};

/** Learns the language of the portal. The English text is the key, so a missing one is readable. */
export async function speak(language) {
  const answer = language && language !== "en" ? await fetch(`languages/${language}.json`) : null;
  words = answer?.ok ? await answer.json() : {};
}

export const say = (text, values = {}) =>
  (words[text] ?? text).replace(/\{(\w+)\}/g, (_, name) => values[name] ?? "");

/** Makes an element. A name that starts with `on` is an event, `data` and `style` take objects. */
export function el(tag, properties = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(properties)) {
    if (value === undefined || value === null) {
      continue;
    }
    if (name === "data") {
      Object.assign(element.dataset, value);
    } else if (name === "style") {
      for (const [key, part] of Object.entries(value)) {
        element.style.setProperty(key, part);
      }
    } else if (name.startsWith("on")) {
      element.addEventListener(name.slice(2), value);
    } else if (name in element) {
      element[name] = value;
    } else {
      element.setAttribute(name, value);
    }
  }
  element.append(...children.flat().filter((child) => child !== null && child !== undefined && child !== false));
  return element;
}

export class Refused extends Error {
  constructor({ code, message }) {
    super(message ?? "The portal does not answer");
    this.code = code;
  }
}

/** Asks the plugin. A refusal carries the code and the words of the plugin. */
export async function ask(method, path, body) {
  const answer = await fetch(`api/${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await answer.text();
  const said = text && answer.headers.get("content-type")?.includes("json") ? JSON.parse(text) : undefined;
  if (!answer.ok) {
    throw new Refused(said ?? {});
  }
  return said;
}

const SHAPES = {
  back: "M15 18l-6-6 6-6",
  check: "M20 6 9 17l-5-5",
  down: "M12 5v14M19 12l-7 7-7-7",
  internet: "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20M2 12h20",
  more: "M9 18l6-6-6-6",
  plus: "M5 12h14M12 5v14",
  port: "M10 8v1M14 8v1M18 8v1M19 17a2 2 0 0 0-1.765 1.059l-.47.882A2 2 0 0 1 15 20H9a2 2 0 0 1-1.765-1.059l-.47-.882A2 2 0 0 0 5 17H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2zM6 8v1",
  router: "M4 14h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2M6.01 18H6M10.01 18H10M15 10v4M17.84 7.17a4 4 0 0 0-5.66 0M20.66 4.34a8 8 0 0 0-11.31 0",
  swap: "M7 15l5 5 5-5M7 9l5-5 5 5",
};

export function icon(name, size = 20) {
  const space = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(space, "svg");
  const path = document.createElementNS(space, "path");
  path.setAttribute("d", SHAPES[name]);
  for (const [key, value] of Object.entries({ viewBox: "0 0 24 24", width: size, height: size, "aria-hidden": true })) {
    svg.setAttribute(key, value);
  }
  svg.append(path);
  return svg;
}
