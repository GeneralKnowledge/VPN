import { describe, expect, it } from "vitest";
import { MOCK_LOCATIONS, placeOf } from "./index";

describe("placeOf", () => {
  it("places a known city, ignoring case, spacing and accents", () => {
    expect(placeOf("GB", "London")).toEqual({ latitude: 51.51, longitude: -0.13 });
    expect(placeOf("us", "  new york ")).toEqual({ latitude: 40.71, longitude: -74.01 });
    expect(placeOf("BR", "São Paulo")).toEqual({ latitude: -23.55, longitude: -46.63 });
  });

  it("falls back to the country's capital for a city it doesn't list", () => {
    expect(placeOf("DE", "Hamburg")).toEqual(placeOf("DE", "Berlin"));
  });

  it("knows nowhere for a country it doesn't list", () => {
    expect(placeOf("ZZ", "Atlantis")).toBeUndefined();
    expect(placeOf("", "")).toBeUndefined();
  });

  it("places every development location at its own city", () => {
    for (const l of MOCK_LOCATIONS) {
      const place = placeOf(l.countryCode, l.city);
      expect(place, `${l.city}`).toBeDefined();
      expect(Math.abs(place!.latitude)).toBeLessThanOrEqual(90);
      expect(Math.abs(place!.longitude)).toBeLessThanOrEqual(180);
    }
    // Two cities in one country don't collapse onto the capital.
    expect(placeOf("US", "Los Angeles")).not.toEqual(placeOf("US", "New York"));
  });
});
