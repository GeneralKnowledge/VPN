@preconcurrency import NorthstarVPNFFI
import MapKit
import SwiftUI

// The server map: the VPN locations on Apple's map, so a server can be
// picked by where it is. Which locations are close enough to share a pin is
// Rust's (`groupPins`, brought over from Soundscape's Radio Map); this only
// draws. Locations the server can't place stay in the list only.

extension PinGroup: Identifiable {
    /// The first location's id.
    public var id: String { ids.first ?? "" }

    var coordinate: CLLocationCoordinate2D {
        CLLocationCoordinate2D(latitude: latitude, longitude: longitude)
    }
}

/// A country's flag, from its ISO code (`GB` → 🇬🇧); a globe when the
/// code isn't two letters.
func flag(_ countryCode: String) -> String {
    let letters = countryCode.uppercased().unicodeScalars
    guard letters.count == 2, letters.allSatisfy({ ("A"..."Z").contains($0) }) else { return "🌐" }
    return String(String.UnicodeScalarView(letters.compactMap { UnicodeScalar(127_397 + $0.value) }))
}

struct ServerMapScreen: View {
    let model: AppModel
    /// Adds this iPhone at the location picked.
    let add: (Location) -> Void
    let canAdd: Bool

    @State private var position: MapCameraPosition = .camera(
        MapCamera(centerCoordinate: CLLocationCoordinate2D(latitude: 35, longitude: 10), distance: 25_000_000)
    )
    @State private var shown = PinArea(
        centerLatitude: 35, centerLongitude: 10, longitudeDelta: 360, width: 390, height: 700
    )
    @State private var pins: [PinGroup] = []
    @State private var selected: Location?
    @State private var opened: PinGroup?

    private var placed: [Location] {
        model.home.locations.filter { $0.latitude != nil && $0.longitude != nil }
    }

    private func location(_ id: String) -> Location? {
        model.home.locations.first { $0.id == id }
    }

    var body: some View {
        Map(position: $position) {
            ForEach(pins) { pin in
                Annotation(pin.ids.count == 1 ? (location(pin.ids[0])?.name ?? "") : "", coordinate: pin.coordinate) {
                    pinView(pin)
                }
                .annotationTitles(.hidden)
            }
        }
        .mapStyle(.hybrid(elevation: .realistic, pointsOfInterest: .excludingAll))
        .mapControls {
            MapCompass()
            MapPitchToggle()
        }
        .onMapCameraChange(frequency: .onEnd) { context in
            shown.centerLatitude = context.region.center.latitude
            shown.centerLongitude = context.region.center.longitude
            shown.longitudeDelta = context.region.span.longitudeDelta
            regroup()
        }
        .onGeometryChange(for: CGSize.self) { $0.size } action: { size in
            shown.width = size.width
            shown.height = size.height
            regroup()
        }
        .onChange(of: model.home.locations) { regroup() }
        .safeAreaInset(edge: .bottom) { card }
        .overlay {
            if placed.isEmpty {
                ContentUnavailableView(
                    model.busy ? "Loading Locations…" : "No Locations on the Map",
                    systemImage: "map",
                    description: Text(model.busy ? "" : "Pick a location from the list instead.")
                )
                .background(.regularMaterial)
            }
        }
        .navigationTitle("Server Map")
        .navigationBarTitleDisplayMode(.inline)
        .sheet(item: $opened) { pin in
            NavigationStack {
                List(pin.ids.compactMap(location), id: \.id) { place in
                    Button {
                        selected = place
                        opened = nil
                    } label: {
                        Label { Text(place.name) } icon: { Text(flag(place.countryCode)) }
                    }
                    .accessibilityIdentifier("serverMap.group.\(place.id)")
                }
                .navigationTitle("\(pin.ids.count) Locations")
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .confirmationAction) {
                        Button("Done") { opened = nil }
                            .accessibilityIdentifier("serverMap.group.done")
                    }
                }
            }
            .presentationDetents([.medium, .large])
        }
        .task { regroup() }
        .accessibilityIdentifier("serverMap")
    }

    /// One pin: the country's flag (the first location's, with how many
    /// share the pin), ringed while picked.
    private func pinView(_ pin: PinGroup) -> some View {
        let first = location(pin.ids[0])
        let count = pin.ids.count
        let picked = selected.map { pin.ids.contains($0.id) } ?? false
        return Button {
            if count == 1 { selected = first } else { opened = pin }
        } label: {
            Text(flag(first?.countryCode ?? ""))
                .font(.system(size: 20))
                .frame(width: 34, height: 34)
                .background(.regularMaterial, in: Circle())
                .overlay(Circle().strokeBorder(picked ? Color.accentColor : Color.white, lineWidth: picked ? 3 : 2))
                .shadow(radius: 2)
                .overlay(alignment: .topTrailing) {
                    if count > 1 {
                        Text(count > 99 ? "99+" : "\(count)")
                            .font(.caption2.weight(.bold))
                            .monospacedDigit()
                            .foregroundStyle(.white)
                            .padding(.horizontal, 5)
                            .padding(.vertical, 1)
                            .background(Color.accentColor, in: Capsule())
                            .offset(x: 8, y: -6)
                    }
                }
        }
        .buttonStyle(.plain)
        .accessibilityLabel(count == 1 ? (first?.name ?? "Location") : "\(count) locations, including \(first?.name ?? "")")
        .accessibilityHint(count == 1 ? "Selects this location" : "Lists the locations here")
        .accessibilityIdentifier(count == 1 ? "serverMap.pin.\(first?.id ?? "")" : "serverMap.groupPin")
    }

    /// The picked location and the button that adds this iPhone there.
    @ViewBuilder
    private var card: some View {
        if let selected {
            HStack(spacing: 12) {
                Text(flag(selected.countryCode)).font(.title)
                Text(selected.name)
                    .font(.headline)
                    .lineLimit(2)
                Spacer()
                Button("Add Here") { add(selected) }
                    .buttonStyle(.borderedProminent)
                    .disabled(!canAdd)
                    .accessibilityLabel("Add this iPhone in \(selected.name)")
                    .accessibilityIdentifier("serverMap.add")
            }
            .padding()
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 16))
            .padding(.horizontal)
            .padding(.bottom, 8)
        }
    }

    /// Groups the placed locations for where the map now is.
    private func regroup() {
        let points = placed.map { PinPlace(id: $0.id, latitude: $0.latitude ?? 0, longitude: $0.longitude ?? 0) }
        pins = groupPins(area: shown, places: points)
        if let current = selected, location(current.id) == nil { selected = nil }
    }
}
