// SPDX-License-Identifier: GPL-3.0-only
//
// Which sender a request comes from, for the brakes only. An address is never stored and never written to a log.

/** An IPv4 address as it is, an IPv6 address as its /64 network: one computer has the whole of it at hand. */
export function network(address) {
  const ip = String(address || 'unbekannt').toLowerCase();
  if (!ip.includes(':')) return ip;
  const mapped = /(?:^|:)((?:\d{1,3}\.){3}\d{1,3})$/.exec(ip);
  if (mapped) return mapped[1];
  const [head, tail] = ip.split('%')[0].split('::');
  const first = head ? head.split(':') : [];
  const last = tail ? tail.split(':') : [];
  const groups = tail === undefined ? first : [...first, ...Array(Math.max(0, 8 - first.length - last.length)).fill('0'), ...last];
  return `${groups.slice(0, 4).map((g) => g.replace(/^0+(?=.)/, '')).join(':')}::/64`;
}

/**
 * The /56 network of an IPv6 address, which one connection usually gets as a whole (256 networks of /64); null for
 * IPv4. It has a higher limit than the /64, so that neighbours in it are not shut out.
 */
export function wideNetwork(address) {
  const near = network(address);
  if (!near.endsWith('::/64')) return null;
  const groups = near.slice(0, -'::/64'.length).split(':');
  return `${groups.slice(0, 3).join(':')}:${(groups[3] ?? '0').padStart(4, '0').slice(0, 2)}00::/56`;
}
