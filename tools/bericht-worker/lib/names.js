// SPDX-License-Identifier: GPL-3.0-only
//
// Whether a name passes for the developer: letters that look alike count as the letter they look like. The program
// holds the same table (`claims_owner` in report_public.rs), `cases.json` holds both to one result.

const ALIKE = {
  х: 'x', χ: 'x', '×': 'x', һ: 'h', η: 'h', а: 'a', α: 'a', '@': 'a', 4: 'a', à: 'a', á: 'a', â: 'a', ã: 'a', ä: 'a', å: 'a', ą: 'a',
  г: 'r', ř: 'r', ŕ: 'r', і: 'i', ι: 'i', ї: 'i', ӏ: 'i', l: 'i', 1: 'i', '|': 'i', '!': 'i', ì: 'i', í: 'i', î: 'i', ï: 'i', ı: 'i',
  ɡ: 'g', ց: 'g', ǵ: 'g', ğ: 'g', 9: 'g', 6: 'g', ħ: 'h',
};

/** The plain letter of a character written in full width or in the letters of mathematics. */
function plain(char) {
  const at = char.codePointAt(0);
  if (at >= 0xff01 && at <= 0xff5e) return String.fromCodePoint(at - 0xfee0);
  if (at >= 0x1d400 && at <= 0x1d6a3) {
    const letter = (at - 0x1d400) % 52;
    return String.fromCharCode(letter < 26 ? 65 + letter : 97 + letter - 26);
  }
  return char;
}

export function claimsOwner(name) {
  let out = '';
  for (const char of String(name)) {
    const low = plain(char).toLowerCase();
    const found = ALIKE[low] ?? low;
    if (/^[a-z0-9]$/.test(found)) out += found;
  }
  return out.includes('xharig');
}
