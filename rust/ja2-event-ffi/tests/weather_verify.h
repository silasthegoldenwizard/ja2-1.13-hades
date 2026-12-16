#pragma once

namespace weather_check {

// Nur für frische Spielfelder mit gesetztem Rückruf und leeren Statusflags.
// Der separate Vergleich prüft alle Zellen und Zufallsabrufe.
inline bool valid(const Ja2WeatherMap& input, Ja2WeatherRandom random,
                  const Ja2WeatherMap& result) noexcept {
    if (!random.draw) return false;
    bool possible = false;
    bool selected = false;
    for (unsigned i = 0; i < 256; ++i) {
        const auto& before = input.cells[i];
        const auto& after = result.cells[i];
        if (before.wet || before.handled || after.chance != before.chance) return false;
        if (i == 255) {
            if (after.wet != before.wet || after.handled != before.handled) return false;
            continue;
        }
        if (after.wet > 1 || after.handled > 1) return false;
        if (after.wet && (!after.handled || !before.chance)) return false;
        possible |= before.chance != 0;
        selected |= after.wet != 0;
    }
    if (!possible) {
        for (const auto& cell : result.cells)
            if (cell.handled) return false;
    }
    return possible == selected;
}

} // namespace weather_check
