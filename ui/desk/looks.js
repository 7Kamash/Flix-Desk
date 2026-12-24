// The looks of the clock and of the date, and the reciters: for the desktop
// and for the panel, which shows each look as it really is.
(() => {
  const HM = '<span class="hm" dir="ltr"><b data-k="hh"></b><i class="colon">:</i><b data-k="mm"></b></span>';
  const PERIOD = '<small class="period" data-k="period"></small>';
  const STAR = '<svg class="star" viewBox="0 0 24 24"><path d="M12 3l2.2 3.6 4.1-1-1 4.1L21 12l-3.7 2.3 1 4.1-4.1-1L12 21l-2.2-3.6-4.1 1 1-4.1L3 12l3.7-2.3-1-4.1 4.1 1z"/></svg>';
  const spoke = (c, k, n, r1, r2, cls) => {
    const a = (k / n) * 2 * Math.PI, p = r => `${(c + r * Math.sin(a)).toFixed(2)}" y@="${(c - r * Math.cos(a)).toFixed(2)}`;
    return `<line class="${cls}" x1="${p(r1).replace('@', 1)}" x2="${p(r2).replace('@', 2)}"/>`;
  };
  const many = (n, f) => Array.from({ length: n }, (_, k) => f(k)).join('');

  const CLOCKS = {
    glass: `<div class="ck-glass fade" data-k="glass"></div>`,
    wave: `<div class="ck-glass fade" data-k="glass" data-wavy="1"></div>`,
    // In the order of src/art/mod.rs, which draws them: all of them need the wallpaper.
    ...Object.fromEntries(['land', 'horizon', 'fog', 'stars', 'beams', 'water', 'carved', 'mirror', 'drip', 'paper'].map(k => [k, `<div class="ck-glass fade" data-k="glass" data-art="${k}"></div>`])),
    minimal: `<div class="ck-minimal fade">${HM}</div>`,
    glow: `<div class="ck-glow fade"><div class="greet" data-k="greet"></div><div class="big" dir="ltr">${HM}${PERIOD}</div></div>`,
    ring: `<div class="ck-ring"><div class="disc glass"></div><svg class="fade" viewBox="0 0 236 236">${many(24, k => spoke(118, k, 24, k % 6 ? 108 : 106, 112, 'tick'))}
      <circle class="track" cx="118" cy="118" r="100"/><circle class="arc" data-k="arc" cx="118" cy="118" r="100" pathLength="1000" stroke-dasharray="0 1000"/><circle class="knob" data-k="knob" r="5" cx="118" cy="18"/></svg>
      <div class="in fade">${HM}${PERIOD}</div></div>`,
    card: `<div class="ck-card glass"><div class="fade">${HM}${PERIOD}</div></div>`,
    line: `<div class="ck-line fade" dir="ltr">${HM}${PERIOD}</div>`,
    analog: `<div class="ck-analog"><div class="disc glass"></div><svg class="fade" viewBox="0 0 240 240">${many(60, k => k % 5 ? spoke(120, k, 60, 108, 111, 'tick') : spoke(120, k, 60, k % 15 ? 101 : 95, 111, 'tick hour'))}
      <line class="hand h" data-k="hour" x1="120" y1="130" x2="120" y2="66"/><line class="hand m" data-k="minute" x1="120" y1="134" x2="120" y2="38"/><circle class="pin" cx="120" cy="120" r="5.500"/></svg></div>`,
    flip: `<div class="ck-flip" dir="ltr"><div class="leaf glass"><b class="fade" data-k="hh"></b></div><div class="leaf glass"><b class="fade" data-k="mm"></b></div></div>`,
    stack: `<div class="ck-stack fade" dir="ltr"><b data-k="hh"></b><b class="mm" data-k="mm"></b></div>`,
    neon: `<div class="ck-neon fade">${HM}</div>`,
    dots: `<div class="ck-dots fade" dir="ltr" data-k="dots"></div>`,
    arabic: `<div class="ck-arabic fade" dir="ltr"><b data-k="hhAr"></b><i class="colon">:</i><b data-k="mmAr"></b></div>`,
  };
  const DATES = {
    plain: '<div class="dt-plain fade"><span class="greg" data-k="greg"></span><i class="sep"></i><span class="hijri" data-k="hijri"></span></div>',
    pill: '<div class="dt-pill glass"><div class="fade"><span class="hijri" data-k="hijri"></span><i class="split"></i><span class="greg" data-k="greg"></span></div></div>',
    stack: '<div class="dt-stack fade"><span class="hijri" data-k="hijri"></span><span class="greg" data-k="greg"></span></div>',
    hero: `<div class="dt-hero fade"><span class="hijri" data-k="hijri"></span><div class="divider"><i></i>${STAR}<i></i></div><span class="greg" data-k="greg"></span></div>`,
    tile: '<div class="dt-tile glass"><div class="fade"><span class="wd" data-k="weekday"></span><b class="greg" data-k="day"></b><span class="greg" data-k="month"></span><b class="hijri" data-k="hday"></b><span class="hijri" data-k="hmonth"></span></div></div>',
  };

  // ---- the time in dots, five wide and seven high; one number is one line
  const DOTS = ['EHJLPHE', '4C4444E', 'EH1248V', 'V2421HE', '26AIV22', 'VGU11HE', '68GUHHE', 'V124888', 'EHHEHHE', 'EHHF12C'];
  const glyph = (rows, w) => `<svg viewBox="0 0 ${w * 10} 70" style="width:${w * 10}px">` + rows.map((r, y) => many(w, x => `<circle class="${r >> (w - 1 - x) & 1 ? 'lit' : ''}" cx="${x * 10 + 5}" cy="${y * 10 + 5}" r="3.700"/>`)).join('') + '</svg>';
  const dots = text => [...text].map(c => c === ':' ? glyph([0, 0, 1, 0, 1, 0, 0], 1) : glyph([...DOTS[+c]].map(d => parseInt(d, 32)), 5)).join('');

  /// The picture of a clock that the program draws. o.arts(time) gives the addresses of all.
  async function sample(el, time, o) {
    const mine = el.dataset.of = time + o.arts.of, all = await o.arts(time);
    if (el.dataset.of !== mine) return;
    const url = all?.[Object.keys(CLOCKS).filter(k => CLOCKS[k].includes('data-art')).indexOf(el.dataset.art)];
    if (!url) return DeskGlass.sample(el, time, [255, 255, 255]);
    const img = new Image(); img.alt = ''; img.src = url; el.replaceChildren(img);
  }

  /// Fills a clock or a date in with a moment. o: { en, hour24, t }
  function paint(root, now, o) {
    const each = (k, f) => root.querySelectorAll(`[data-k="${k}"]`).forEach(f), put = (k, v) => each(k, el => el.textContent !== v && (el.textContent = v));
    const h = now.getHours(), m = now.getMinutes(), two = n => String(n).padStart(2, '0');
    const hh = two(o.hour24 ? h : h % 12 || 12), arabic = s => s.replace(/\d/g, d => '٠١٢٣٤٥٦٧٨٩'[d]);
    put('hh', hh); put('mm', two(m)); put('hhAr', arabic(hh)); put('mmAr', arabic(two(m)));
    put('period', o.hour24 ? '' : o.t(h < 12 ? 'am' : 'pm'));
    put('greet', o.t(h >= 4 && h < 12 ? 'morning' : h >= 12 && h < 17 && o.en ? 'afternoon' : 'evening'));
    // On the desktop the glass is cut from the wallpaper (glassClock() in desk.js).
    each('glass', el => o.wall ? el.dataset.time = hh + ':' + two(m) : el.dataset.art && o.arts ? sample(el, hh + ':' + two(m), o) : DeskGlass.sample(el, hh + ':' + two(m), o.ink ?? [255, 255, 255], el.dataset.wavy));
    each('dots', el => el.dataset.of !== hh + m && (el.innerHTML = dots(hh + ':' + two(m)), el.dataset.of = hh + m));
    const turn = (k, deg, c) => each(k, el => el.setAttribute('transform', `rotate(${deg} ${c} ${c})`));
    turn('hour', (h % 12) * 30 + m / 2, 120); turn('minute', m * 6, 120);
    // the ring: how much of the day has passed
    const day = (h * 60 + m) / 1440, a = day * 2 * Math.PI;
    each('arc', el => el.setAttribute('stroke-dasharray', `${(day * 1000).toFixed(1)} 1000`));
    each('knob', el => { el.setAttribute('cx', (118 + 100 * Math.sin(a)).toFixed(2)); el.setAttribute('cy', (118 - 100 * Math.cos(a)).toFixed(2)); });
    const greg = f => new Intl.DateTimeFormat(o.en ? 'en-GB' : 'ar-u-nu-latn', f).format(now);
    const hijri = f => new Intl.DateTimeFormat(o.en ? 'en-u-ca-islamic-umalqura' : 'ar-SA-u-ca-islamic-umalqura-nu-latn', f).format(now);
    put('greg', greg({ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }));
    put('hijri', hijri({ day: 'numeric', month: 'long', year: 'numeric' }));
    put('weekday', greg({ weekday: 'long' })); put('day', String(now.getDate())); put('month', greg({ month: 'long', year: 'numeric' }));
    put('hday', hijri({ day: 'numeric' })); put('hmonth', hijri({ month: 'long', year: 'numeric' }));
  }

  const RECITERS = [
    // [key, bit rate or folder, Arabic name, English name]
    ["ar.alafasy",128,"مشاري راشد العفاسي","Mishary Alafasy"],
    ["ar.abdulbasitmurattal",64,"عبد الباسط عبد الصمد (مرتّل)","Abdul Basit (Murattal)"],
    ["ar.abdulsamad",64,"عبد الباسط عبد الصمد (مجوّد)","Abdul Basit (Mujawwad)"],
    ["ar.husary",128,"محمود خليل الحصري (مرتّل)","Al-Husary (Murattal)"],
    ["ar.husarymujawwad",128,"محمود خليل الحصري (مجوّد)","Al-Husary (Mujawwad)"],
    ["ar.minshawi",128,"محمد صديق المنشاوي (مرتّل)","Al-Minshawi (Murattal)"],
    ["ar.mahermuaiqly",128,"ماهر المعيقلي","Maher Al-Muaiqly"],
    ["ar.abdurrahmaansudais",64,"عبد الرحمن السديس","Abdurrahman As-Sudais"],
    ["ar.saoodshuraym",64,"سعود الشريم","Saud Ash-Shuraym"],
    ["ar.shaatree",128,"أبو بكر الشاطري","Abu Bakr Ash-Shatri"],
    ["ar.ahmedajamy",128,"أحمد بن علي العجمي","Ahmed Al-Ajamy"],
    ["ar.hudhaify",128,"علي بن عبد الرحمن الحذيفي","Ali Al-Hudhaify"],
    ["ar.muhammadayyoub",128,"محمد أيوب","Muhammad Ayyub"],
    ["ar.muhammadjibreel",128,"محمد جبريل","Muhammad Jibreel"],
    ["ar.abdullahbasfar",192,"عبد الله بصفر","Abdullah Basfar"],
    ["ar.hanirifai",192,"هاني الرفاعي","Hani Ar-Rifai"],
    ["ar.aymanswoaid",64,"أيمن رشدي سويد","Ayman Suwaid"],
    ["ar.ibrahimakhbar",32,"إبراهيم الأخضر","Ibrahim Al-Akhdar"],
    ["ar.parhizgar",48,"شهريار پرهيزگار","Shahriar Parhizgar"],
    ["ea.ghamadi_40kbps","Ghamadi_40kbps","سعد الغامدي","Saad Al-Ghamdi"],
    ["ea.yasser_ad-dussary_128kbps","Yasser_Ad-Dussary_128kbps","ياسر الدوسري","Yasser Al-Dosari"],
    ["ea.nasser_alqatami_128kbps","Nasser_Alqatami_128kbps","ناصر القطامي","Nasser Al-Qatami"],
    ["ea.fares_abbad_64kbps","Fares_Abbad_64kbps","فارس عباد","Fares Abbad"],
    ["ea.abdullaah_3awwaad_al-juhaynee_128kbps","Abdullaah_3awwaad_Al-Juhaynee_128kbps","عبد الله عواد الجهني","Abdullah Al-Juhany"],
    ["ea.salah_al_budair_128kbps","Salah_Al_Budair_128kbps","صلاح البدير","Salah Al-Budair"],
    ["ea.khaalid_abdullaah_al-qahtaanee_192kbps","Khaalid_Abdullaah_al-Qahtaanee_192kbps","خالد القحطاني","Khalid Al-Qahtani"],
    ["ea.muhsin_al_qasim_192kbps","Muhsin_Al_Qasim_192kbps","محسن القاسم","Muhsin Al-Qasim"],
    ["ea.abdullah_matroud_128kbps","Abdullah_Matroud_128kbps","عبد الله المطرود","Abdullah Al-Matroud"],
    ["ea.ali_jaber_64kbps","Ali_Jaber_64kbps","علي جابر","Ali Jaber"],
    ["ea.salaah_abdulrahman_bukhatir_128kbps","Salaah_AbdulRahman_Bukhatir_128kbps","صلاح بو خاطر","Salah Bukhatir"],
    ["ea.yaser_salamah_128kbps","Yaser_Salamah_128kbps","ياسر سلامة","Yaser Salamah"],
    ["ea.akram_alalaqimy_128kbps","Akram_AlAlaqimy_128kbps","أكرم العلاقمي","Akram Al-Alaqimy"],
    ["ea.sahl_yassin_128kbps","Sahl_Yassin_128kbps","سهل ياسين","Sahl Yassin"],
    ["ea.ali_hajjaj_alsuesy_128kbps","Ali_Hajjaj_AlSuesy_128kbps","علي حجاج السويسي","Ali Hajjaj As-Suesy"],
    ["ea.mohammad_al_tablaway_128kbps","Mohammad_al_Tablaway_128kbps","محمد محمود الطبلاوي","Mohammad Al-Tablawi"],
    ["ea.mahmoud_ali_al_banna_32kbps","mahmoud_ali_al_banna_32kbps","محمود علي البنا","Mahmoud Ali Al-Banna"],
    ["ea.ahmed_neana_128kbps","Ahmed_Neana_128kbps","أحمد نعينع","Ahmed Neana"],
    ["ea.minshawy_mujawwad_192kbps","Minshawy_Mujawwad_192kbps","محمد صديق المنشاوي (مجوّد)","Al-Minshawi (Mujawwad)"],
    ["ea.husary_muallim_128kbps","Husary_Muallim_128kbps","محمود خليل الحصري (المعلّم)","Al-Husary (Teacher)"],
    ["ea.muhammad_abdulkareem_128kbps","Muhammad_AbdulKareem_128kbps","محمد عبد الكريم","Muhammad Abdulkareem"],
    ["ea.khalefa_al_tunaiji_64kbps","khalefa_al_tunaiji_64kbps","خليفة الطنيجي","Khalifa Al-Tunaiji"],
    ["ea.aziz_alili_128kbps","aziz_alili_128kbps","عزيز عليلي","Aziz Alili"],
    ["ea.karim_mansoori_40kbps","Karim_Mansoori_40kbps","كريم منصوري","Karim Mansoori"],
    ["ea.warsh_ibrahim_aldosary_128kbps","warsh/warsh_ibrahim_aldosary_128kbps","إبراهيم الدوسري (برواية ورش)","Ibrahim Al-Dosary (Warsh)"],
    ["ea.warsh_yassin_al_jazaery_64kbps","warsh/warsh_yassin_al_jazaery_64kbps","ياسين الجزائري (برواية ورش)","Yassin Al-Jazaery (Warsh)"],
    ["ea.warsh_abdul_basit_128kbps","warsh/warsh_Abdul_Basit_128kbps","عبد الباسط عبد الصمد (برواية ورش)","Abdul Basit (Warsh)"],
  ];
  /// Who recites the adhkar: [key, Arabic name, English name, only in the
  /// morning]. Where the recordings are is in src/recording.rs.
  const VOICES = [
    ['alafasy', 'مشاري راشد العفاسي', 'Mishary Alafasy'], ['abbad', 'فارس عباد', 'Fares Abbad'], ['jibreel', 'محمد جبريل', 'Muhammad Jibreel'], ['otaibi', 'سلمان العتيبي', 'Salman Al-Otaibi'],
    ['rifai', 'هاني الرفاعي', 'Hani Ar-Rifai'], ['asiri', 'عبد العزيز العسيري', 'Abdulaziz Al-Asiri'], ['sahood', 'عبد الرحمن صاهود', 'Abdulrahman Sahood'], ['abkar', 'إدريس أبكر', 'Idris Abkar'],
    ['labban', 'فيصل لبان', 'Faisal Labban'], ['ibrahim', 'عبد العزيز بن إبراهيم', 'Abdulaziz bin Ibrahim'], ['muaiqly', 'ماهر المعيقلي', 'Maher Al-Muaiqly', true], ['asmari', 'عبد الله الأسمري', 'Abdullah Al-Asmari', true],
    ['failakawi', 'ياسر الفيلكاوي', 'Yasser Al-Failakawi', true], ['ghamdi', 'سعد الغامدي', 'Saad Al-Ghamdi', true], ['dosari', 'ياسر الدوسري', 'Yasser Al-Dosari', true],
  ];
  /// By the alphabet of the language they are shown in.
  const sorted = (list, name, lang) => { const by = new Intl.Collator(lang === 'en' ? 'en' : 'ar'); return [...list].sort((a, b) => by.compare(name(a), name(b))); };
  globalThis.DeskLooks = { CLOCKS, DATES, RECITERS, VOICES, sorted, paint };
})();
