// Prayer times, worked out here from the sun's position (the method of PrayTimes.org), so they need no connection.
// Used by the page and by the background (for the alert at each prayer). No window, no DOM.
(() => {
  if (globalThis.MonQuranPrayer) return;

  // fajr and isha: an angle of the sun below the horizon, or for isha a number of minutes after maghrib
  const METHODS = {
    makkah: { id: 4, ar: "أم القرى (مكة المكرمة)", en: "Umm al-Qura, Makkah", fajr: 18.5, isha: { min: 90, ramadan: 120 } },
    jordan: { id: 23, ar: "وزارة الأوقاف الأردنية (الأردن وفلسطين)", en: "Ministry of Awqaf, Jordan (Jordan, Palestine)", fajr: 18, isha: 18, tune: { maghrib: 5 } },
    egypt: { id: 5, ar: "الهيئة المصرية العامة للمساحة", en: "Egyptian General Authority", fajr: 19.5, isha: 17.5 },
    mwl: { id: 3, ar: "رابطة العالم الإسلامي", en: "Muslim World League", fajr: 18, isha: 17 },
    karachi: { id: 1, ar: "جامعة العلوم الإسلامية، كراتشي", en: "University of Islamic Sciences, Karachi", fajr: 18, isha: 18 },
    isna: { id: 2, ar: "الجمعية الإسلامية لأمريكا الشمالية", en: "Islamic Society of North America", fajr: 15, isha: 15 },
    dubai: { id: 16, ar: "الإمارات (دبي)", en: "UAE (Dubai)", fajr: 18.2, isha: 18.2, tune: { dhuhr: 3, asr: 1, maghrib: 3 } },
    kuwait: { id: 9, ar: "الكويت", en: "Kuwait", fajr: 18, isha: 17.5 },
    qatar: { id: 10, ar: "قطر", en: "Qatar", fajr: 18, isha: { min: 90 } },
    turkey: { id: 13, ar: "رئاسة الشؤون الدينية التركية", en: "Diyanet, Turkey", fajr: 18, isha: 17, tune: { sunrise: -7, dhuhr: 5, asr: 4, maghrib: 7 } },
    morocco: { id: 21, ar: "المغرب", en: "Morocco", fajr: 19, isha: 17, tune: { dhuhr: 5, maghrib: 5 } },
    sea: { id: 17, ar: "ماليزيا وإندونيسيا وسنغافورة", en: "Malaysia, Indonesia, Singapore", fajr: 20, isha: 18 },
    france: { id: 12, ar: "اتحاد المنظمات الإسلامية في فرنسا", en: "UOIF, France", fajr: 12, isha: 12 },
  };

  // [key, Arabic name, English name, latitude, longitude, time zone, usual method]
  const CITIES = [
    ["makkah", "مكة المكرمة", "Makkah", 21.4225, 39.8262, "Asia/Riyadh", "makkah"],
    ["madinah", "المدينة المنورة", "Madinah", 24.4672, 39.6024, "Asia/Riyadh", "makkah"],
    ["riyadh", "الرياض", "Riyadh", 24.7136, 46.6753, "Asia/Riyadh", "makkah"],
    ["jeddah", "جدة", "Jeddah", 21.4858, 39.1925, "Asia/Riyadh", "makkah"],
    ["dammam", "الدمام", "Dammam", 26.4207, 50.0888, "Asia/Riyadh", "makkah"],
    ["khobar", "الخبر", "Khobar", 26.2172, 50.1971, "Asia/Riyadh", "makkah"],
    ["hofuf", "الأحساء", "Al-Ahsa", 25.3833, 49.5833, "Asia/Riyadh", "makkah"],
    ["taif", "الطائف", "Taif", 21.2703, 40.4158, "Asia/Riyadh", "makkah"],
    ["abha", "أبها", "Abha", 18.2164, 42.5053, "Asia/Riyadh", "makkah"],
    ["tabuk", "تبوك", "Tabuk", 28.3835, 36.5662, "Asia/Riyadh", "makkah"],
    ["buraidah", "بريدة", "Buraidah", 26.326, 43.975, "Asia/Riyadh", "makkah"],
    ["hail", "حائل", "Hail", 27.5114, 41.7208, "Asia/Riyadh", "makkah"],
    ["jazan", "جازان", "Jazan", 16.8892, 42.5511, "Asia/Riyadh", "makkah"],
    ["najran", "نجران", "Najran", 17.5656, 44.2289, "Asia/Riyadh", "makkah"],
    ["yanbu", "ينبع", "Yanbu", 24.0895, 38.0618, "Asia/Riyadh", "makkah"],
    ["dubai", "دبي", "Dubai", 25.2048, 55.2708, "Asia/Dubai", "dubai"],
    ["abudhabi", "أبوظبي", "Abu Dhabi", 24.4539, 54.3773, "Asia/Dubai", "dubai"],
    ["sharjah", "الشارقة", "Sharjah", 25.3463, 55.4209, "Asia/Dubai", "dubai"],
    ["alain", "العين", "Al Ain", 24.2075, 55.7447, "Asia/Dubai", "dubai"],
    ["kuwait", "الكويت", "Kuwait City", 29.3759, 47.9774, "Asia/Kuwait", "kuwait"],
    ["doha", "الدوحة", "Doha", 25.2854, 51.531, "Asia/Qatar", "qatar"],
    ["manama", "المنامة", "Manama", 26.2285, 50.586, "Asia/Bahrain", "makkah"],
    ["muscat", "مسقط", "Muscat", 23.588, 58.3829, "Asia/Muscat", "mwl"],
    ["sanaa", "صنعاء", "Sanaa", 15.3694, 44.191, "Asia/Aden", "makkah"],
    ["aden", "عدن", "Aden", 12.7855, 45.0187, "Asia/Aden", "makkah"],
    ["baghdad", "بغداد", "Baghdad", 33.3152, 44.3661, "Asia/Baghdad", "mwl"],
    ["basra", "البصرة", "Basra", 30.5085, 47.7804, "Asia/Baghdad", "mwl"],
    ["mosul", "الموصل", "Mosul", 36.3489, 43.1577, "Asia/Baghdad", "mwl"],
    ["erbil", "أربيل", "Erbil", 36.1911, 44.0092, "Asia/Baghdad", "mwl"],
    ["najaf", "النجف", "Najaf", 31.996, 44.3148, "Asia/Baghdad", "mwl"],
    ["amman", "عمّان", "Amman", 31.9539, 35.9106, "Asia/Amman", "jordan"],
    ["irbid", "إربد", "Irbid", 32.5556, 35.85, "Asia/Amman", "jordan"],
    ["zarqa", "الزرقاء", "Zarqa", 32.0728, 36.088, "Asia/Amman", "jordan"],
    ["jerusalem", "القدس", "Jerusalem", 31.7683, 35.2137, "Asia/Jerusalem", "jordan"],
    ["gaza", "غزة", "Gaza", 31.5017, 34.4668, "Asia/Gaza", "jordan"],
    ["hebron", "الخليل", "Hebron", 31.5326, 35.0998, "Asia/Hebron", "jordan"],
    ["nablus", "نابلس", "Nablus", 32.2211, 35.2544, "Asia/Hebron", "jordan"],
    ["damascus", "دمشق", "Damascus", 33.5138, 36.2765, "Asia/Damascus", "mwl"],
    ["aleppo", "حلب", "Aleppo", 36.2021, 37.1343, "Asia/Damascus", "mwl"],
    ["homs", "حمص", "Homs", 34.7324, 36.7137, "Asia/Damascus", "mwl"],
    ["beirut", "بيروت", "Beirut", 33.8938, 35.5018, "Asia/Beirut", "mwl"],
    ["tripolilb", "طرابلس (لبنان)", "Tripoli, Lebanon", 34.4367, 35.8497, "Asia/Beirut", "mwl"],
    ["cairo", "القاهرة", "Cairo", 30.0444, 31.2357, "Africa/Cairo", "egypt"],
    ["giza", "الجيزة", "Giza", 30.0131, 31.2089, "Africa/Cairo", "egypt"],
    ["alexandria", "الإسكندرية", "Alexandria", 31.2001, 29.9187, "Africa/Cairo", "egypt"],
    ["mansoura", "المنصورة", "Mansoura", 31.0409, 31.3785, "Africa/Cairo", "egypt"],
    ["tanta", "طنطا", "Tanta", 30.7865, 31.0004, "Africa/Cairo", "egypt"],
    ["portsaid", "بورسعيد", "Port Said", 31.2653, 32.3019, "Africa/Cairo", "egypt"],
    ["luxor", "الأقصر", "Luxor", 25.6872, 32.6396, "Africa/Cairo", "egypt"],
    ["aswan", "أسوان", "Aswan", 24.0889, 32.8998, "Africa/Cairo", "egypt"],
    ["khartoum", "الخرطوم", "Khartoum", 15.5007, 32.5599, "Africa/Khartoum", "egypt"],
    ["tripoli", "طرابلس (ليبيا)", "Tripoli, Libya", 32.8872, 13.1913, "Africa/Tripoli", "egypt"],
    ["benghazi", "بنغازي", "Benghazi", 32.1167, 20.0667, "Africa/Tripoli", "egypt"],
    ["tunis", "تونس", "Tunis", 36.8065, 10.1815, "Africa/Tunis", "mwl"],
    ["sfax", "صفاقس", "Sfax", 34.7406, 10.7603, "Africa/Tunis", "mwl"],
    ["algiers", "الجزائر", "Algiers", 36.7538, 3.0588, "Africa/Algiers", "mwl"],
    ["oran", "وهران", "Oran", 35.6971, -0.6308, "Africa/Algiers", "mwl"],
    ["constantine", "قسنطينة", "Constantine", 36.365, 6.6147, "Africa/Algiers", "mwl"],
    ["casablanca", "الدار البيضاء", "Casablanca", 33.5731, -7.5898, "Africa/Casablanca", "morocco"],
    ["rabat", "الرباط", "Rabat", 34.0209, -6.8416, "Africa/Casablanca", "morocco"],
    ["marrakesh", "مراكش", "Marrakesh", 31.6295, -7.9811, "Africa/Casablanca", "morocco"],
    ["fes", "فاس", "Fes", 34.0181, -5.0078, "Africa/Casablanca", "morocco"],
    ["tangier", "طنجة", "Tangier", 35.7595, -5.834, "Africa/Casablanca", "morocco"],
    ["agadir", "أكادير", "Agadir", 30.4278, -9.5981, "Africa/Casablanca", "morocco"],
    ["nouakchott", "نواكشوط", "Nouakchott", 18.0735, -15.9582, "Africa/Nouakchott", "mwl"],
    ["mogadishu", "مقديشو", "Mogadishu", 2.0469, 45.3182, "Africa/Mogadishu", "mwl"],
    ["djibouti", "جيبوتي", "Djibouti", 11.5721, 43.1456, "Africa/Djibouti", "mwl"],
    ["istanbul", "إسطنبول", "Istanbul", 41.0082, 28.9784, "Europe/Istanbul", "turkey"],
    ["ankara", "أنقرة", "Ankara", 39.9334, 32.8597, "Europe/Istanbul", "turkey"],
    ["izmir", "إزمير", "Izmir", 38.4237, 27.1428, "Europe/Istanbul", "turkey"],
    ["bursa", "بورصة", "Bursa", 40.1885, 29.061, "Europe/Istanbul", "turkey"],
    ["tehran", "طهران", "Tehran", 35.6892, 51.389, "Asia/Tehran", "mwl"],
    ["karachi", "كراتشي", "Karachi", 24.8607, 67.0011, "Asia/Karachi", "karachi"],
    ["lahore", "لاهور", "Lahore", 31.5204, 74.3587, "Asia/Karachi", "karachi"],
    ["islamabad", "إسلام آباد", "Islamabad", 33.6844, 73.0479, "Asia/Karachi", "karachi"],
    ["kabul", "كابل", "Kabul", 34.5553, 69.2075, "Asia/Kabul", "karachi"],
    ["delhi", "دلهي", "Delhi", 28.6139, 77.209, "Asia/Kolkata", "karachi"],
    ["mumbai", "مومباي", "Mumbai", 19.076, 72.8777, "Asia/Kolkata", "karachi"],
    ["hyderabad", "حيدر آباد", "Hyderabad", 17.385, 78.4867, "Asia/Kolkata", "karachi"],
    ["dhaka", "دكا", "Dhaka", 23.8103, 90.4125, "Asia/Dhaka", "karachi"],
    ["jakarta", "جاكرتا", "Jakarta", -6.2088, 106.8456, "Asia/Jakarta", "sea"],
    ["kualalumpur", "كوالالمبور", "Kuala Lumpur", 3.139, 101.6869, "Asia/Kuala_Lumpur", "sea"],
    ["singapore", "سنغافورة", "Singapore", 1.3521, 103.8198, "Asia/Singapore", "sea"],
    ["lagos", "لاغوس", "Lagos", 6.5244, 3.3792, "Africa/Lagos", "mwl"],
    ["kano", "كانو", "Kano", 12.0022, 8.592, "Africa/Lagos", "mwl"],
    ["dakar", "داكار", "Dakar", 14.7167, -17.4677, "Africa/Dakar", "mwl"],
    ["london", "لندن", "London", 51.5074, -0.1278, "Europe/London", "mwl"],
    ["birmingham", "برمنغهام", "Birmingham", 52.4862, -1.8904, "Europe/London", "mwl"],
    ["manchester", "مانشستر", "Manchester", 53.4808, -2.2426, "Europe/London", "mwl"],
    ["paris", "باريس", "Paris", 48.8566, 2.3522, "Europe/Paris", "mwl"],
    ["marseille", "مارسيليا", "Marseille", 43.2965, 5.3698, "Europe/Paris", "mwl"],
    ["lyon", "ليون", "Lyon", 45.764, 4.8357, "Europe/Paris", "mwl"],
    ["berlin", "برلين", "Berlin", 52.52, 13.405, "Europe/Berlin", "mwl"],
    ["hamburg", "هامبورغ", "Hamburg", 53.5511, 9.9937, "Europe/Berlin", "mwl"],
    ["munich", "ميونخ", "Munich", 48.1351, 11.582, "Europe/Berlin", "mwl"],
    ["frankfurt", "فرانكفورت", "Frankfurt", 50.1109, 8.6821, "Europe/Berlin", "mwl"],
    ["amsterdam", "أمستردام", "Amsterdam", 52.3676, 4.9041, "Europe/Amsterdam", "mwl"],
    ["brussels", "بروكسل", "Brussels", 50.8503, 4.3517, "Europe/Brussels", "mwl"],
    ["stockholm", "ستوكهولم", "Stockholm", 59.3293, 18.0686, "Europe/Stockholm", "mwl"],
    ["madrid", "مدريد", "Madrid", 40.4168, -3.7038, "Europe/Madrid", "mwl"],
    ["rome", "روما", "Rome", 41.9028, 12.4964, "Europe/Rome", "mwl"],
    ["moscow", "موسكو", "Moscow", 55.7558, 37.6173, "Europe/Moscow", "mwl"],
    ["newyork", "نيويورك", "New York", 40.7128, -74.006, "America/New_York", "isna"],
    ["chicago", "شيكاغو", "Chicago", 41.8781, -87.6298, "America/Chicago", "isna"],
    ["houston", "هيوستن", "Houston", 29.7604, -95.3698, "America/Chicago", "isna"],
    ["detroit", "ديترويت", "Detroit", 42.3314, -83.0458, "America/Detroit", "isna"],
    ["losangeles", "لوس أنجلوس", "Los Angeles", 34.0522, -118.2437, "America/Los_Angeles", "isna"],
    ["toronto", "تورونتو", "Toronto", 43.6532, -79.3832, "America/Toronto", "isna"],
    ["montreal", "مونتريال", "Montreal", 45.5017, -73.5673, "America/Toronto", "isna"],
    ["sydney", "سيدني", "Sydney", -33.8688, 151.2093, "Australia/Sydney", "mwl"],
    ["melbourne", "ملبورن", "Melbourne", -37.8136, 144.9631, "Australia/Melbourne", "mwl"],
  ];

  const rad = (d) => (d * Math.PI) / 180, deg = (r) => (r * 180) / Math.PI;
  const fix = (a, b) => ((a % b) + b) % b;
  function julian(y, m, d) {
    if (m <= 2) {
      y--;
      m += 12;
    }
    const A = Math.floor(y / 100), B = 2 - A + Math.floor(A / 4);
    return Math.floor(365.25 * (y + 4716)) + Math.floor(30.6001 * (m + 1)) + d + B - 1524.5;
  }
  function sun(jd) {
    const D = jd - 2451545.0;
    const g = fix(357.529 + 0.98560028 * D, 360), q = fix(280.459 + 0.98564736 * D, 360);
    const L = fix(q + 1.915 * Math.sin(rad(g)) + 0.02 * Math.sin(rad(2 * g)), 360);
    const e = 23.439 - 0.00000036 * D;
    const RA = fix(deg(Math.atan2(Math.cos(rad(e)) * Math.sin(rad(L)), Math.cos(rad(L)))) / 15, 24);
    return { decl: deg(Math.asin(Math.sin(rad(e)) * Math.sin(rad(L)))), eqt: q / 15 - RA };
  }

  // the zone's offset from UTC, in hours, at a given moment
  function zoneOffset(tz, at) {
    const p = {};
    for (const x of new Intl.DateTimeFormat("en-US", { timeZone: tz, hourCycle: "h23", year: "numeric", month: "numeric", day: "numeric", hour: "numeric", minute: "numeric", second: "numeric" }).formatToParts(at))
      p[x.type] = +x.value;
    return (Date.UTC(p.year, p.month - 1, p.day, p.hour % 24, p.minute, p.second) - Math.floor(at / 1000) * 1000) / 3600e3;
  }
  // the calendar day at the place, for a moment
  function dayAt(tz, at) {
    const p = {};
    for (const x of new Intl.DateTimeFormat("en-US", { timeZone: tz, year: "numeric", month: "numeric", day: "numeric" }).formatToParts(at)) p[x.type] = +x.value;
    return [p.year, p.month, p.day];
  }
  const inRamadan = (tz, at) => new Intl.DateTimeFormat("en-u-ca-islamic-umalqura", { timeZone: tz, month: "numeric" }).format(at) === "9";

  // the six times of one day at a place, as moments (ms); place = { lat, lng, tz, method }, asr: "std" or "hanafi"
  function day(place, y, m, d, methodId, asr) {
    const M = METHODS[methodId] || METHODS[place.method] || METHODS.mwl, lat = place.lat, lng = place.lng;
    const jd = julian(y, m, d) - lng / (15 * 24), factor = asr === "hanafi" ? 2 : 1;
    const midDay = (t) => fix(12 - sun(jd + t).eqt, 24);
    const angleTime = (angle, t, ccw) => {
      const { decl } = sun(jd + t), noon = midDay(t);
      const v = (-Math.sin(rad(angle)) - Math.sin(rad(decl)) * Math.sin(rad(lat))) / (Math.cos(rad(decl)) * Math.cos(rad(lat)));
      if (v < -1 || v > 1) return NaN;
      const T = deg(Math.acos(v)) / 15;
      return noon + (ccw ? -T : T);
    };
    const asrTime = (t) => {
      const { decl } = sun(jd + t);
      return angleTime(-deg(Math.atan(1 / (factor + Math.tan(rad(Math.abs(lat - decl)))))), t);
    };
    const ishaAngle = typeof M.isha === "number" ? M.isha : null;
    let g = { fajr: 5, sunrise: 6, dhuhr: 12, asr: 13, sunset: 18, isha: 18 }, t;
    for (let k = 0; k < 2; k++) {
      t = {
        fajr: angleTime(M.fajr, g.fajr / 24, true),
        sunrise: angleTime(0.833, g.sunrise / 24, true),
        dhuhr: midDay(g.dhuhr / 24),
        asr: asrTime(g.asr / 24),
        sunset: angleTime(0.833, g.sunset / 24),
        isha: ishaAngle == null ? NaN : angleTime(ishaAngle, g.isha / 24),
      };
      for (const key in t) if (!isNaN(t[key])) g[key] = t[key];
    }
    const noonUtc = Date.UTC(y, m - 1, d, 12), tz = zoneOffset(place.tz, noonUtc), shift = tz - lng / 15;
    for (const key in t) t[key] += shift;
    t.maghrib = t.sunset;
    if (ishaAngle == null) t.isha = t.maghrib + ((inRamadan(place.tz, noonUtc) && M.isha.ramadan) || M.isha.min) / 60;
    // far from the equator, where the sun does not sink far enough: a share of the night, by the angle
    const night = fix(t.sunrise - t.sunset, 24);
    const fp = (M.fajr / 60) * night;
    if (isNaN(t.fajr) || t.sunrise - t.fajr > fp) t.fajr = t.sunrise - fp;
    if (ishaAngle != null) {
      const ip = (ishaAngle / 60) * night;
      if (isNaN(t.isha) || t.isha - t.sunset > ip) t.isha = t.sunset + ip;
    }
    const base = Date.UTC(y, m - 1, d) - tz * 3600e3, out = {};
    // to the nearest minute, as the calendars print them
    // the authority's own minutes added to some times (tune), as its printed calendar has them
    for (const key of ["fajr", "sunrise", "dhuhr", "asr", "maghrib", "isha"]) out[key] = base + (Math.round(t[key] * 60) + ((M.tune && M.tune[key]) || 0)) * 60e3;
    return out;
  }

  const NAMES = {
    ar: { fajr: "الفجر", sunrise: "الشروق", dhuhr: "الظهر", jumuah: "الجمعة", asr: "العصر", maghrib: "المغرب", isha: "العشاء" },
    en: { fajr: "Fajr", sunrise: "Sunrise", dhuhr: "Dhuhr", jumuah: "Jumu'ah", asr: "Asr", maghrib: "Maghrib", isha: "Isha" },
  };
  // Friday's dhuhr is Jumu'ah
  const isFriday = (tz, at) => new Intl.DateTimeFormat("en-US", { timeZone: tz, weekday: "short" }).format(at) === "Fri";
  const ORDER = ["fajr", "sunrise", "dhuhr", "asr", "maghrib", "isha"];
  const PRAYERS = ["fajr", "dhuhr", "asr", "maghrib", "isha"];
  // ---- the official times, from AlAdhan (api.aladhan.com): a month at a time, kept in storage so they work offline
  const pad = (n) => String(n).padStart(2, "0");
  const dayKey = (y, m, d) => `${y}-${pad(m)}-${pad(d)}`;
  async function fetchMonth(place, methodId, y, m) {
    const M = METHODS[methodId] || METHODS.mwl;
    const url = `https://api.aladhan.com/v1/calendar/${y}/${m}?latitude=${place.lat}&longitude=${place.lng}&method=${M.id}&school=0&iso8601=true&timezonestring=${encodeURIComponent(place.tz)}`;
    const res = await fetch(url, { cache: "no-store" });
    if (!res.ok) throw new Error("HTTP " + res.status);
    const { data } = await res.json(), days = {};
    for (const x of data) {
      const [dd, mm, yy] = x.date.gregorian.date.split("-").map(Number), T = x.timings, out = {};
      const pairs = { fajr: T.Fajr, sunrise: T.Sunrise, dhuhr: T.Dhuhr, asr: T.Asr, maghrib: T.Maghrib, isha: T.Isha };
      for (const k in pairs) out[k] = Date.parse(String(pairs[k]).split(" ")[0]);
      if (Object.values(out).every((v) => !isNaN(v))) days[dayKey(yy, mm, dd)] = out;
    }
    if (!Object.keys(days).length) throw new Error("empty");
    return days;
  }
  const signature = (place, methodId) => `${(+place.lat).toFixed(4)},${(+place.lng).toFixed(4)},${place.tz},${methodId}`;
  // the days for this month (and the next, near its end); fetched once, then read from storage
  async function loadTable(place, methodId, now = Date.now()) {
    const sig = signature(place, methodId);
    const { prayerTable } = await chrome.storage.local.get("prayerTable");
    const cache = prayerTable && prayerTable.sig === sig ? prayerTable : { sig, months: {}, days: {} };
    const want = new Set([now, now + 36 * 3600e3].map((t) => dayAt(place.tz, t).slice(0, 2).join("-")));
    let changed = cache !== prayerTable, failed = false;
    for (const ym of want) {
      if (cache.months[ym]) continue;
      const [y, m] = ym.split("-").map(Number);
      try {
        Object.assign(cache.days, await fetchMonth(place, methodId, y, m));
        cache.months[ym] = Date.now();
        changed = true;
      } catch (e) {
        failed = true;
      }
    }
    // the past is not needed
    const old = dayKey(...dayAt(place.tz, now - 3 * 864e5));
    for (const k of Object.keys(cache.days)) if (k < old) (delete cache.days[k], (changed = true));
    if (changed) await chrome.storage.local.set({ prayerTable: cache });
    const [y, m, d] = dayAt(place.tz, now);
    return { days: cache.days, official: !!cache.days[dayKey(y, m, d)], failed };
  }

  // today's times at the place, and the next prayer (tomorrow's fajr after isha); from the official table when it has the day
  // tune: the person's own minutes for each time, to match their mosque's calendar
  function today(place, methodId, asr, now = Date.now(), table, tune) {
    const days = (table && table.days) || {};
    const shift = (t) => {
      if (!tune) return t;
      const o = {};
      for (const k in t) o[k] = t[k] + (tune[k] || 0) * 60e3;
      return o;
    };
    const [y, m, d] = dayAt(place.tz, now), times = shift(days[dayKey(y, m, d)] || day(place, y, m, d, methodId, asr));
    let next = PRAYERS.find((k) => times[k] > now), at;
    if (next) at = times[next];
    else {
      const t2 = new Date(Date.UTC(y, m - 1, d + 1));
      next = "fajr";
      const k2 = [t2.getUTCFullYear(), t2.getUTCMonth() + 1, t2.getUTCDate()];
      at = shift(days[dayKey(...k2)] || day(place, ...k2, methodId, asr)).fajr;
    }
    return { times, next, at };
  }

  // the method each country's own calendars follow; the rest, the Muslim World League's
  const COUNTRY = {
    SA: "makkah", YE: "makkah", BH: "makkah", AE: "dubai", KW: "kuwait", QA: "qatar", OM: "mwl",
    JO: "jordan", PS: "jordan", EG: "egypt", SD: "egypt", LY: "egypt", SY: "mwl", LB: "mwl", IQ: "mwl",
    TR: "turkey", MA: "morocco", PK: "karachi", IN: "karachi", BD: "karachi", AF: "karachi",
    MY: "sea", ID: "sea", SG: "sea", BN: "sea", US: "isna", CA: "isna", FR: "france",
  };
  const methodFor = (cc) => COUNTRY[(cc || "").toUpperCase()] || "mwl";
  const cityPlace = (c) => c && { key: c[0], ar: c[1], en: c[2], lat: c[3], lng: c[4], tz: c[5], method: c[6] };
  const city = (key) => cityPlace(CITIES.find((c) => c[0] === key));
  // a first guess from the browser's time zone, before anything is chosen
  function guess() {
    let tz = "";
    try {
      tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
    } catch (e) {}
    return cityPlace(CITIES.find((c) => c[5] === tz));
  }
  function nearest(lat, lng) {
    let best = null, bd = Infinity;
    for (const c of CITIES) {
      const dl = rad(c[3] - lat), dg = rad(c[4] - lng);
      const a = Math.sin(dl / 2) ** 2 + Math.cos(rad(lat)) * Math.cos(rad(c[3])) * Math.sin(dg / 2) ** 2;
      if (a < bd) {
        bd = a;
        best = c;
      }
    }
    return { city: cityPlace(best), km: 2 * 6371 * Math.asin(Math.sqrt(bd)) };
  }

  // The one reckoning of Flix Desk: the desktop and Notchi both ask here, with the
  // same settings and the same kept table, so that they never say another time.
  // settings(): { place, method, source, tune }; kept(): what is kept, prayerTable in it
  function reckoning(settings, kept) {
    const place = () => settings().place ?? guess(), method = (p) => (METHODS[settings().method] ? settings().method : p.method);
    const table = (p) => { const t = kept().prayerTable; return settings().source === "online" && t && t.sig === signature(p, method(p)) ? t : null; };
    let of = "";
    return {
      place,
      day: (p, now = Date.now()) => today(p, method(p), "std", now, table(p), settings().tune),
      // Gets the official times when they are missing. One page at a time: the next finds them kept.
      async load(changed) {
        const p = place(), is = JSON.stringify([p, settings().method, settings().source, new Date().toDateString()]);
        if (of === is) return;
        of = is;
        if (settings().source !== "online" || !p) return;
        const get = () => loadTable(p, method(p)).catch(() => null);
        const got = await (navigator.locks ? navigator.locks.request("prayer-times", get) : get());
        // Without a connection it is tried again in a while.
        if (!got?.official && of === is) setTimeout(() => { if (of === is) { of = ""; this.load(changed); } }, 10 * 60e3);
        changed?.();
      },
    };
  }

  globalThis.MonQuranPrayer = { reckoning, METHODS, CITIES, NAMES, ORDER, PRAYERS, day, today, loadTable, city, guess, nearest, zoneOffset, isFriday, methodFor };
})();
