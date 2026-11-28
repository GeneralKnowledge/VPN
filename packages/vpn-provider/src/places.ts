/**
 * Where a VPN location is on the map. The provider names a city and a
 * country, never coordinates, so the app's server map places them from
 * these tables: the city when we know it, else the country's capital, else
 * nowhere (the app then lists it but leaves it off the map). Coordinates
 * are rounded to two decimals: a city's centre, not a data centre.
 */

export interface Place {
  latitude: number;
  longitude: number;
}

/** Cities VPN providers commonly list, keyed `CC:city` (lower case). */
const CITIES: Record<string, [number, number]> = {
  "gb:london": [51.51, -0.13],
  "gb:manchester": [53.48, -2.24],
  "gb:edinburgh": [55.95, -3.19],
  "gb:glasgow": [55.86, -4.25],
  "ie:dublin": [53.35, -6.26],
  "fr:paris": [48.86, 2.35],
  "fr:marseille": [43.3, 5.37],
  "de:frankfurt": [50.11, 8.68],
  "de:berlin": [52.52, 13.4],
  "de:munich": [48.14, 11.58],
  "de:dusseldorf": [51.23, 6.77],
  "de:nuremberg": [49.45, 11.08],
  "nl:amsterdam": [52.37, 4.9],
  "be:brussels": [50.85, 4.35],
  "lu:luxembourg": [49.61, 6.13],
  "ch:zurich": [47.38, 8.54],
  "ch:geneva": [46.2, 6.14],
  "at:vienna": [48.21, 16.37],
  "es:madrid": [40.42, -3.7],
  "es:barcelona": [41.39, 2.17],
  "pt:lisbon": [38.72, -9.14],
  "it:milan": [45.46, 9.19],
  "it:rome": [41.9, 12.5],
  "se:stockholm": [59.33, 18.07],
  "no:oslo": [59.91, 10.75],
  "dk:copenhagen": [55.68, 12.57],
  "fi:helsinki": [60.17, 24.94],
  "is:reykjavik": [64.15, -21.94],
  "pl:warsaw": [52.23, 21.01],
  "cz:prague": [50.08, 14.44],
  "sk:bratislava": [48.15, 17.11],
  "hu:budapest": [47.5, 19.04],
  "ro:bucharest": [44.43, 26.1],
  "bg:sofia": [42.7, 23.32],
  "gr:athens": [37.98, 23.73],
  "rs:belgrade": [44.79, 20.45],
  "hr:zagreb": [45.81, 15.98],
  "si:ljubljana": [46.06, 14.51],
  "ee:tallinn": [59.44, 24.75],
  "lv:riga": [56.95, 24.11],
  "lt:vilnius": [54.69, 25.28],
  "ua:kyiv": [50.45, 30.52],
  "md:chisinau": [47.01, 28.86],
  "tr:istanbul": [41.01, 28.98],
  "il:tel aviv": [32.09, 34.78],
  "ae:dubai": [25.2, 55.27],
  "za:johannesburg": [-26.2, 28.05],
  "eg:cairo": [30.04, 31.24],
  "ng:lagos": [6.52, 3.38],
  "us:new york": [40.71, -74.01],
  "us:new jersey": [40.06, -74.41],
  "us:washington": [38.91, -77.04],
  "us:ashburn": [39.04, -77.49],
  "us:boston": [42.36, -71.06],
  "us:atlanta": [33.75, -84.39],
  "us:miami": [25.76, -80.19],
  "us:chicago": [41.88, -87.63],
  "us:dallas": [32.78, -96.8],
  "us:houston": [29.76, -95.37],
  "us:denver": [39.74, -104.99],
  "us:phoenix": [33.45, -112.07],
  "us:las vegas": [36.17, -115.14],
  "us:los angeles": [34.05, -118.24],
  "us:san jose": [37.34, -121.89],
  "us:san francisco": [37.77, -122.42],
  "us:seattle": [47.61, -122.33],
  "ca:toronto": [43.65, -79.38],
  "ca:montreal": [45.5, -73.57],
  "ca:vancouver": [49.28, -123.12],
  "mx:mexico city": [19.43, -99.13],
  "br:sao paulo": [-23.55, -46.63],
  "ar:buenos aires": [-34.6, -58.38],
  "cl:santiago": [-33.45, -70.67],
  "co:bogota": [4.71, -74.07],
  "jp:tokyo": [35.68, 139.69],
  "jp:osaka": [34.69, 135.5],
  "kr:seoul": [37.57, 126.98],
  "hk:hong kong": [22.32, 114.17],
  "tw:taipei": [25.03, 121.57],
  "sg:singapore": [1.35, 103.82],
  "my:kuala lumpur": [3.14, 101.69],
  "th:bangkok": [13.76, 100.5],
  "vn:hanoi": [21.03, 105.85],
  "id:jakarta": [-6.21, 106.85],
  "ph:manila": [14.6, 120.98],
  "in:mumbai": [19.08, 72.88],
  "in:bangalore": [12.97, 77.59],
  "au:sydney": [-33.87, 151.21],
  "au:melbourne": [-37.81, 144.96],
  "au:perth": [-31.95, 115.86],
  "au:brisbane": [-27.47, 153.03],
  "nz:auckland": [-36.85, 174.76],
};

/** Each country's capital (or main city), for cities not listed above. */
const COUNTRIES: Record<string, [number, number]> = {
  gb: [51.51, -0.13], ie: [53.35, -6.26], fr: [48.86, 2.35], de: [52.52, 13.4],
  nl: [52.37, 4.9], be: [50.85, 4.35], lu: [49.61, 6.13], ch: [46.95, 7.45],
  at: [48.21, 16.37], es: [40.42, -3.7], pt: [38.72, -9.14], it: [41.9, 12.5],
  se: [59.33, 18.07], no: [59.91, 10.75], dk: [55.68, 12.57], fi: [60.17, 24.94],
  is: [64.15, -21.94], pl: [52.23, 21.01], cz: [50.08, 14.44], sk: [48.15, 17.11],
  hu: [47.5, 19.04], ro: [44.43, 26.1], bg: [42.7, 23.32], gr: [37.98, 23.73],
  rs: [44.79, 20.45], hr: [45.81, 15.98], si: [46.06, 14.51], ee: [59.44, 24.75],
  lv: [56.95, 24.11], lt: [54.69, 25.28], ua: [50.45, 30.52], md: [47.01, 28.86],
  al: [41.33, 19.82], ba: [43.86, 18.41], mk: [42.0, 21.43], me: [42.44, 19.26],
  cy: [35.19, 33.38], mt: [35.9, 14.51], ge: [41.72, 44.79], am: [40.18, 44.51],
  tr: [39.93, 32.86], il: [31.77, 35.21], ae: [24.45, 54.38], sa: [24.71, 46.68],
  qa: [25.29, 51.53], za: [-25.75, 28.19], eg: [30.04, 31.24], ng: [9.08, 7.4],
  ke: [-1.29, 36.82], ma: [34.02, -6.84], us: [38.91, -77.04], ca: [45.42, -75.7],
  mx: [19.43, -99.13], br: [-15.79, -47.88], ar: [-34.6, -58.38], cl: [-33.45, -70.67],
  co: [4.71, -74.07], pe: [-12.05, -77.04], jp: [35.68, 139.69], kr: [37.57, 126.98],
  hk: [22.32, 114.17], tw: [25.03, 121.57], sg: [1.35, 103.82], my: [3.14, 101.69],
  th: [13.76, 100.5], vn: [21.03, 105.85], id: [-6.21, 106.85], ph: [14.6, 120.98],
  in: [28.61, 77.21], pk: [33.68, 73.05], bd: [23.81, 90.41], kz: [51.17, 71.45],
  au: [-35.28, 149.13], nz: [-41.29, 174.78],
};

function key(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .trim()
    .toLowerCase();
}

/** Where `city`, `countryCode` is, or `undefined` when we don't know. */
export function placeOf(countryCode: string, city: string): Place | undefined {
  const cc = key(countryCode);
  const found = CITIES[`${cc}:${key(city)}`] ?? COUNTRIES[cc];
  return found ? { latitude: found[0], longitude: found[1] } : undefined;
}
