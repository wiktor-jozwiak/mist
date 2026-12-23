.pragma library
// Live wallpapers (components/LiveWall.qml, shaders/live.frag). Dark, low-contrast glow scenes tuned to
// the desktop widgets: white text stays readable, the teal accent (#8ad6d0) fits every palette.
// mode (shaders/live.frag): 3 silk, 5 horizon, 9 topo, 12 dunes, 14 mountains. shader: "toon" -> shaders/toon.frag (fairy tales, 0..9), "fx" -> shaders/fx.frag, "scenic" -> shaders/scenic.frag (landscapes, 0..14), "vivid" -> shaders/vivid.frag (night scenes, 0..7), res = render scale. weather: the scene itself follows the weather (LiveWall.weatherMode).
// stars / vig / bright -> shader `opt`. auto: palette follows the real sun (and the weather), see day().
// sun (horizon without auto): [x, y, disc size, strength], strength < 0 = moon.
var list = [
    // ---- follow the sun and the weather
    { id: "day", desc: "Nad chmurami. Słońce, księżyc i kolory nieba są takie jak teraz za oknem.", cat: "auto", shader: "scenic", res: 0.75, name: "Nad chmurami", mode: 13, auto: true, c: ["#06121e", "#123e6a", "#2a78a6", "#9ad8e0"], stars: 0, vig: 0.45, bright: 0.88, speed: 1 },
    { id: "horizon", desc: "Morze i niebo. Słońce albo księżyc stoją tam, gdzie naprawdę są.", cat: "auto", name: "Horyzont", mode: 5, auto: true, c: ["#06121e", "#123e6a", "#2a78a6", "#9ad8e0"], stars: 0, vig: 0.7, bright: 0.85, speed: 1 },
    { id: "peaks", desc: "Warstwy gór, mgła w dolinach, prawdziwe słońce i księżyc.", cat: "auto", name: "Góry", mode: 14, auto: true, c: ["#06121e", "#123e6a", "#2a78a6", "#9ad8e0"], stars: 0, vig: 0.7, bright: 0.9, speed: 1 },
    { id: "window", desc: "To, co za oknem: deszcz na szybie, śnieg, mgła, gwiazdy albo góry.", cat: "auto", name: "Za oknem", mode: 14, auto: true, weather: true, c: ["#06121e", "#123e6a", "#2a78a6", "#9ad8e0"], stars: 0, vig: 0.75, bright: 0.9, speed: 1 },
    // ---- cartoons (shaders/toon.frag, full resolution)
    { id: "castle", desc: "Bajkowy zamek na skale ponad chmurami, w oknach pali się światło.", cat: "toon", shader: "toon", res: 1, name: "Zamek nad chmurami", mode: 0, c: ["#141230", "#4a3f86", "#d8788a", "#ffc890"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "islands", desc: "Wyspy w powietrzu: chata, wiatrak, wodospady i most linowy.", cat: "toon", shader: "toon", res: 1, name: "Latające wyspy", mode: 9, c: ["#152040", "#3c64a8", "#d89aa4", "#ffd8a4"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "whales", desc: "Wieloryb z gwiazdami na grzbiecie płynie przez morze chmur.", cat: "toon", shader: "toon", res: 1, name: "Wieloryb w chmurach", mode: 1, c: ["#070b22", "#1d2f66", "#5a78b8", "#c8d4f4"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "fox", desc: "Lis siedzi na śniegu i patrzy na zorzę.", cat: "toon", shader: "toon", res: 1, name: "Lis i zorza", mode: 2, c: ["#040a18", "#10283f", "#35d89a", "#8a62e0"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "mushrooms", desc: "Domki w grzybach, brukowana ścieżka i świecące kapelusze.", cat: "toon", shader: "toon", res: 0.8, name: "Wioska grzybów", mode: 3, c: ["#04090f", "#0e2c38", "#3a8a80", "#ffe08a"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "balloons", desc: "Balony nad górską doliną o świcie, w dole mgła.", cat: "toon", shader: "toon", res: 0.8, name: "Balony", mode: 4, c: ["#141a34", "#4668a4", "#e09a8c", "#ffd6a0"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "lighthouse", desc: "Latarnia na klifie, jej światło krąży nad morzem.", cat: "toon", shader: "toon", res: 1, name: "Latarnia morska", mode: 5, c: ["#080d22", "#1f2f5c", "#5c6a9c", "#e0a890"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "cat", desc: "Kot na dachu patrzy na księżyc nad starym miastem.", cat: "toon", shader: "toon", res: 1, name: "Kot nad miastem", mode: 6, c: ["#0a0c24", "#2a2c60", "#8a5c8c", "#ffcf98"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "koi", desc: "Karpie koi pływają wśród liści i kwiatów lotosu.", cat: "toon", shader: "toon", res: 1, name: "Karpie koi", mode: 7, c: ["#04161a", "#0f4448", "#4aa89c", "#d8f0d8"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    { id: "owl", desc: "Sowa na gałęzi, za nią ogromny księżyc.", cat: "toon", shader: "toon", res: 1, name: "Sowa i księżyc", mode: 8, c: ["#070d20", "#1c305a", "#5a78a0", "#ffe2b0"], stars: 0, vig: 0.4, bright: 0.92, speed: 1 },
    // ---- calm
    { id: "mist", desc: "Rzędy świerków toną w porannej mgle, nad nimi słońce.", cat: "calm", shader: "scenic", res: 0.75, name: "Mgła w lesie", mode: 5, c: ["#07131a", "#1e4252", "#5c8c9a", "#ffd8b0"], stars: 0, vig: 0.45, bright: 0.85, speed: 1 },
    { id: "nebula", desc: "Obłoki gazu podświetlone przez gromadę młodych gwiazd.", cat: "calm", shader: "scenic", res: 0.75, name: "Mgławica", mode: 1, c: ["#05040d", "#1c2a6e", "#c04a86", "#ffb48a"], stars: 0, vig: 0.5, bright: 0.92, speed: 0.7 },
    { id: "silk", desc: "Fałdy światła jak przesuwająca się tkanina.", cat: "calm", name: "Jedwab", mode: 3, c: ["#070a10", "#122c3e", "#225862", "#3c7a78"], stars: 0, vig: 0.85, bright: 0.8, speed: 1 },
    { id: "topo", desc: "Poziomice mapy, które powoli płyną i zmieniają kształt.", cat: "calm", name: "Topografia", mode: 9, c: ["#05090f", "#0b1a26", "#3a8a8a", "#8ad6d0"], stars: 0, vig: 0.85, bright: 0.85, speed: 0.8 },
    { id: "map", desc: "Poziomice w ciepłym bursztynie, jak stara mapa.", cat: "calm", name: "Mapa", mode: 9, c: ["#0a0706", "#1a120c", "#8a5a2a", "#ecc48e"], stars: 0, vig: 0.85, bright: 0.8, speed: 0.8 },
    { id: "dunes", desc: "Wydmy o zmierzchu, piasek wiejący z grzbietów.", cat: "calm", res: 0.5, name: "Wydmy", mode: 12, c: ["#0a0608", "#241628", "#7a4226", "#d8985a"], stars: 0.5, vig: 0.8, bright: 0.85, speed: 1 },
    { id: "snow", desc: "Chata w górach nocą: światło w oknach, dym z komina, padający śnieg.", cat: "calm", shader: "scenic", res: 0.75, name: "Zimowa chata", mode: 7, c: ["#050a18", "#142650", "#5a7cb0", "#d4e4ff"], stars: 0, vig: 0.45, bright: 0.9, speed: 1 },
    // ---- lively, shaders/fx.frag and shaders/scenic.frag
    { id: "warp", desc: "Gwiazdy rozciągają się w smugi wśród obłoków gazu.", cat: "live", shader: "vivid", res: 1, name: "Hiperprzestrzeń", mode: 7, c: ["#03040a", "#2a3a8a", "#8ad6ff", "#ffffff"], stars: 0, vig: 0.6, bright: 0.92, speed: 1 },
    { id: "storm", desc: "Burzowy front nad morzem, smugi deszczu i rzadkie, łagodne błyskawice.", cat: "live", shader: "scenic", res: 0.75, name: "Burza nad morzem", mode: 12, c: ["#070b14", "#1c2b42", "#5a7894", "#e0a878"], stars: 0, vig: 0.5, bright: 0.92, speed: 1 },
    { id: "fire", desc: "Ognisko na polanie, obok namiot, iskry lecą ku gwiazdom.", cat: "live", shader: "vivid", res: 1, name: "Ognisko", mode: 0, c: ["#03050c", "#0e1830", "#ff4a14", "#ffa83a"], stars: 0, vig: 0.6, bright: 0.92, speed: 1 },
    { id: "fireworks", desc: "Fajerwerki nad miastem odbijają się w rzece.", cat: "live", shader: "vivid", res: 0.75, name: "Fajerwerki", mode: 1, c: ["#03040c", "#1a1a40", "#f05aa8", "#ffd060"], stars: 0, vig: 0.6, bright: 0.92, speed: 1 },
    { id: "galaxy", desc: "Galaktyka spiralna: pył w ramionach i złote jądro.", cat: "live", shader: "scenic", res: 0.75, name: "Galaktyka", mode: 2, c: ["#020208", "#2a48a8", "#8ab4f0", "#ffd8a0"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "hole", desc: "Czarna dziura zakrzywia światło rozżarzonego dysku i gwiazd.", cat: "live", shader: "vivid", res: 0.75, name: "Czarna dziura", mode: 6, c: ["#010104", "#1a1030", "#ff8a3a", "#fff0c0"], stars: 0, vig: 0.6, bright: 0.92, speed: 1 },
    { id: "ocean", desc: "Otwarte morze o zachodzie, słońce kładzie się na falach.", cat: "live", shader: "scenic", res: 0.75, name: "Ocean o zachodzie", mode: 3, c: ["#060d20", "#25386e", "#c06a78", "#ffb070"], stars: 0, vig: 0.45, bright: 0.88, speed: 0.9 },
    { id: "meadow", desc: "Trawy i maki na wietrze pod zachodzącym słońcem.", cat: "live", shader: "scenic", res: 1, name: "Łąka o zachodzie", mode: 4, c: ["#0c0f14", "#39407a", "#c9687a", "#ffb474"], stars: 0, vig: 0.45, bright: 0.85, speed: 1 },
    { id: "auroralake", desc: "Zorza nad górami, chata na brzegu, wszystko odbija się w jeziorze.", cat: "live", shader: "vivid", res: 1, name: "Zorza nad jeziorem", mode: 2, c: ["#02060e", "#0b1a33", "#3ee0a0", "#9a6af0"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "auroraclassic", desc: "Miękkie wstęgi zorzy nad ciemnymi górami i spokojnym jeziorem.", cat: "live", shader: "fx", res: 0.5, name: "Zorza klasyczna", mode: 22, c: ["#02060e", "#0b1a33", "#3ee0a0", "#9a6af0"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "neoncity", desc: "Wieżowce we mgle, światła okien odbijają się w wodzie.", cat: "live", shader: "scenic", res: 0.75, name: "Miasto nad wodą", mode: 10, c: ["#06061a", "#241c56", "#b0488e", "#ffb27a"], stars: 0, vig: 0.45, bright: 0.92, speed: 1 },
    { id: "earth", desc: "Ziemia z orbity: chmury, światła miast i słońce nad krawędzią.", cat: "live", shader: "scenic", res: 0.75, name: "Ziemia z orbity", mode: 9, c: ["#010208", "#0e3a78", "#4a9cf0", "#ffd8a8"], stars: 0, vig: 0.35, bright: 0.95, speed: 1 },
    { id: "planet", desc: "Planeta z pierścieniami w świetle odległej gwiazdy.", cat: "live", shader: "fx", res: 1, name: "Pierścienie", mode: 25, c: ["#010205", "#141a3a", "#c89a6a", "#f0dcb0"], stars: 0, vig: 0.55, bright: 0.95, speed: 1 },
    { id: "deep", desc: "Meduzy unoszą się w snopach światła z powierzchni.", cat: "live", shader: "fx", res: 1, name: "Głębina", mode: 27, c: ["#01060f", "#0a3a5a", "#3ac0e0", "#b48ad6"], stars: 0, vig: 0.55, bright: 0.95, speed: 1 },
    { id: "deep2", desc: "Różowe i bursztynowe meduzy w fioletowej toni.", cat: "live", shader: "fx", res: 1, name: "Meduzy", mode: 27, c: ["#06030f", "#2a1a5a", "#f05aa8", "#ffb86a"], stars: 0, vig: 0.55, bright: 0.95, speed: 1 },
    { id: "eclipse", desc: "Całkowite zaćmienie: korona Słońca wokół czarnej tarczy.", cat: "live", shader: "fx", res: 1, name: "Zaćmienie", mode: 28, c: ["#020206", "#141a3a", "#ff9a4a", "#fff0d0"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "eclipse2", desc: "Zaćmienie w zimnym, błękitnym świetle.", cat: "live", shader: "fx", res: 1, name: "Zaćmienie błękit", mode: 28, c: ["#01030a", "#0a1a3a", "#3a8ad0", "#d8f0ff"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "lanterns", desc: "Setki lampionów nad jeziorem i światełka na wodzie.", cat: "live", shader: "vivid", res: 1, name: "Lampiony", mode: 3, c: ["#040612", "#1a2450", "#ff8a3a", "#ffd890"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "sakura", desc: "Kwitnąca wiśnia, wulkan w śniegu i płatki nad jeziorem.", cat: "live", shader: "vivid", res: 1, name: "Sakura", mode: 4, c: ["#0a0614", "#2a1a4a", "#ff9ac0", "#ffe8f0"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "train", desc: "Nocny pociąg jedzie po kamiennym wiadukcie nad jeziorem.", cat: "live", shader: "vivid", res: 1, name: "Nocny pociąg", mode: 5, c: ["#03050e", "#16224a", "#8ad6ff", "#ffc878"], stars: 0, vig: 0.5, bright: 0.95, speed: 1 },
    { id: "rain", desc: "Krople spływają po szybie, za nią rozmyte światła ulicy.", cat: "live", shader: "scenic", res: 0.75, name: "Deszcz na szybie", mode: 6, c: ["#050912", "#16294a", "#f0a050", "#6ac8dc"], stars: 0, vig: 0.5, bright: 0.9, speed: 1 },
    { id: "stars", desc: "Droga Mleczna nad górskim jeziorem, czasem spadająca gwiazda.", cat: "calm", shader: "scenic", res: 0.75, name: "Droga Mleczna", mode: 0, c: ["#03050f", "#13244e", "#6f7cc4", "#ffcfa2"], stars: 0, vig: 0.4, bright: 0.95, speed: 1 },
    { id: "fireflies", desc: "Świetliki krążą po mglistej polanie w lesie.", cat: "live", shader: "scenic", res: 0.75, name: "Świetliki", mode: 8, c: ["#020807", "#0c2a2c", "#3a7a68", "#f0e070"], stars: 0, vig: 0.45, bright: 0.95, speed: 1 },
    { id: "waves", desc: "Sploty cienkich nici światła. Z muzyką rosną.", cat: "live", shader: "scenic", res: 1, name: "Nici światła", mode: 11, c: ["#04060f", "#3a7af0", "#5ae0d0", "#c07af0"], stars: 0, vig: 0.5, bright: 0.92, speed: 1 },
    { id: "synth", desc: "Paskowane słońce, góry i neonowa siatka, lata 80.", cat: "live", shader: "scenic", res: 1, name: "Synthwave", mode: 14, c: ["#080414", "#33125a", "#f0428e", "#ffc060"], stars: 0, vig: 0.45, bright: 0.9, speed: 1 }
]

var cats = [
    { id: "auto", name: "Same się dopasowują", hint: "pora dnia · pogoda" },
    { id: "calm", name: "Spokojne", hint: "" },
    { id: "live", name: "Żywe", hint: "" },
    { id: "toon", name: "Bajki", hint: "postacie i ilustracje" }
]
function inCat(c) { return list.filter(function (p) { return p.cat === c }) }

// tempo chip in the picker -> speed multiplier
var tempos = [
    { id: "calm", name: "Spokojnie", k: 0.55 },
    { id: "normal", name: "Normalnie", k: 1 },
    { id: "fast", name: "Dynamicznie", k: 2 }
]

function get(id) {
    for (var i = 0; i < list.length; i++) if (list[i].id === id) return list[i]
    return null
}
function tempo(id) {
    for (var i = 0; i < tempos.length; i++) if (tempos[i].id === id) return tempos[i].k
    return 1
}

// palettes by sun altitude (degrees): night, blue hour, golden hour, morning, midday
var keys = [
    { alt: -18, c: ["#03060e", "#0c1736", "#1f3170", "#3a3384"], stars: 0.9 },
    { alt: -7, c: ["#060a1c", "#1a2656", "#45428a", "#b06a86"], stars: 0.35 },
    { alt: 1, c: ["#0e0812", "#2c1c48", "#b0564a", "#f0a060"], stars: 0 },
    { alt: 12, c: ["#071624", "#164a7a", "#2f86b0", "#8ad6d0"], stars: 0 },
    { alt: 35, c: ["#06121e", "#123e6a", "#2a78a6", "#9ad8e0"], stars: 0 }
]

function hex(c) { return [parseInt(c.substr(1, 2), 16) / 255, parseInt(c.substr(3, 2), 16) / 255, parseInt(c.substr(5, 2), 16) / 255] }
function css(v) {
    var s = "#"
    for (var i = 0; i < 3; i++) { var n = Math.round(Math.max(0, Math.min(1, v[i])) * 255); s += (n < 16 ? "0" : "") + n.toString(16) }
    return s
}
function mix(a, b, k) { return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k] }

// colours + stars for the sun at `alt`, dulled by clouds (0..1) and wetness (rain / snow): grey, darker, no stars
function day(alt, cloud, wet) {
    var i = 0
    while (i < keys.length - 2 && alt > keys[i + 1].alt) i++
    var a = keys[i], b = keys[i + 1]
    var k = Math.max(0, Math.min(1, (alt - a.alt) / (b.alt - a.alt)))
    k = k * k * (3 - 2 * k)
    var dull = Math.min(1, 0.55 * cloud + (wet ? 0.3 : 0))
    var c = []
    for (var j = 0; j < 4; j++) {
        var v = mix(hex(a.c[j]), hex(b.c[j]), k)
        var g = 0.3 * v[0] + 0.55 * v[1] + 0.15 * v[2]
        v = mix(v, [g * 0.95, g, g * 1.08], dull * 0.45)
        c.push(css([v[0] * (1 - 0.1 * dull), v[1] * (1 - 0.1 * dull), v[2] * (1 - 0.1 * dull)]))
    }
    return { c: c, stars: (a.stars + (b.stars - a.stars) * k) * (1 - cloud), dull: dull }
}
