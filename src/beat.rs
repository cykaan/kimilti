// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Finding the beat of a song: read a `.wav`, measure where the sound gets suddenly louder
//! (drum hits, plucked notes), and find the steady pulse in those moments.
//!
//! Reads MP3 (with the pure-Rust `nanomp3` decoder) and uncompressed WAV (8/16/24/32-bit PCM
//! or 32/64-bit float); other formats can be converted with any audio tool first.

/// A song's pulse: beats per minute and when the first beat falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tempo {
    pub bpm: f64,
    /// Time of the first beat, in seconds (less than one beat in).
    pub first: f64,
}

impl Tempo {
    /// Seconds per beat.
    pub fn spb(&self) -> f64 {
        60.0 / self.bpm
    }
}

/// What the analysis found.
#[derive(Debug, Clone)]
pub struct Song {
    pub tempo: Tempo,
    /// Length of the song in seconds.
    pub length: f64,
    /// Drum hits (bass drum and snare): time in seconds and strength (0..1, 1 = the loudest).
    pub hits: Vec<(f64, f64)>,
    /// Its quiet and loud parts in order, covering the whole song.
    pub sections: Vec<Section>,
}

/// A stretch of a song that stays about as loud and full: a quiet verse, a chorus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    pub start: f64,
    pub end: f64,
    /// 0 for the song's quietest part, 1 for its loudest.
    pub energy: f64,
}

impl Song {
    /// Average energy (0..1) from time `a` to `b`.
    pub fn energy(&self, a: f64, b: f64) -> f64 {
        let (mut sum, mut time) = (0.0, 0.0);
        for s in &self.sections {
            let t = (b.min(s.end) - a.max(s.start)).max(0.0);
            sum += s.energy * t;
            time += t;
        }
        if time > 0.0 {
            sum / time
        } else {
            1.0
        }
    }
}

/// Mono samples and their rate.
#[derive(Debug)]
pub struct Audio {
    pub rate: u32,
    pub samples: Vec<f32>,
}

const MAX_SECONDS: f64 = 1200.0;

/// Reads a song: MP3 or WAV, told apart by their contents.
pub fn read_audio(b: &[u8]) -> Result<Audio, String> {
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE" {
        return read_wav(b);
    }
    if b.starts_with(b"ID3") || nanomp3::detect(b) {
        return read_mp3(b);
    }
    Err(
        "not an MP3 or WAV file (convert other formats, like m4a or ogg, to mp3 or wav first)"
            .into(),
    )
}

/// Decodes an MP3 and mixes it down to one channel.
pub fn read_mp3(b: &[u8]) -> Result<Audio, String> {
    let mut r = nanomp3::Reader::<_, f32>::new(std::io::Cursor::new(b))
        .map_err(|e| format!("cannot read MP3: {e:?}"))?;
    let rate = r.sample_rate();
    let channels = r.channels().map(|c| c.num() as usize).unwrap_or(0);
    if channels == 0 || !(4000..=384_000).contains(&rate) {
        return Err("MP3 has no sound in it".into());
    }
    let max = (MAX_SECONDS * rate as f64) as usize;
    let mut samples = Vec::new();
    let mut buf = vec![0f32; 4096 * channels];
    loop {
        let n = r
            .read(&mut buf)
            .map_err(|e| format!("MP3 is damaged: {e:?}"))?;
        if n == 0 {
            break;
        }
        for frame in buf[..n].chunks(channels) {
            let v = frame.iter().sum::<f32>() / channels as f32;
            samples.push(if v.is_finite() { v } else { 0.0 });
        }
        if samples.len() > max {
            return Err("song is longer than 20 minutes".into());
        }
    }
    if samples.is_empty() {
        return Err("MP3 has no sound in it".into());
    }
    Ok(Audio { rate, samples })
}

/// Reads an uncompressed `.wav` and mixes it down to one channel.
pub fn read_wav(b: &[u8]) -> Result<Audio, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let u16_at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (mut fmt, mut data) = (None, None);
    let mut i = 12;
    while i + 8 <= b.len() {
        let size = u32_at(i + 4) as usize;
        let body = i + 8;
        let end = body.saturating_add(size).min(b.len());
        match &b[i..i + 4] {
            b"fmt " if end - body >= 16 => fmt = Some(body),
            b"data" => data = Some((body, end)),
            _ => {}
        }
        i = body.saturating_add(size).saturating_add(size & 1);
    }
    let f = fmt.ok_or("WAV file has no format chunk")?;
    let (d0, d1) = data.ok_or("WAV file has no sound data")?;
    let mut format = u16_at(f);
    let channels = u16_at(f + 2) as usize;
    let rate = u32_at(f + 4);
    let bits = u16_at(f + 14) as usize;
    if format == 0xFFFE && f + 26 <= b.len() {
        format = u16_at(f + 24); // extensible: the real format is the sub-format's first two bytes
    }
    if channels == 0 || !(4000..=384_000).contains(&rate) {
        return Err(format!("unusual WAV: {channels} channels at {rate} Hz"));
    }
    let width = bits / 8;
    let sample = |p: usize| -> Option<f32> {
        let s = &b[p..p + width];
        Some(match (format, bits) {
            (1, 8) => (s[0] as f32 - 128.0) / 128.0,
            (1, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
            (1, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8_388_608.0,
            (1, 32) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0,
            (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            (3, 64) => f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]) as f32,
            _ => return None,
        })
    };
    if !matches!((format, bits), (1, 8 | 16 | 24 | 32) | (3, 32 | 64)) {
        return Err(format!(
            "WAV sample format not supported (format {format}, {bits} bits); use 16-bit PCM"
        ));
    }
    let frame = width * channels;
    let n = (d1 - d0) / frame;
    if n as f64 / rate as f64 > MAX_SECONDS {
        return Err("song is longer than 20 minutes".into());
    }
    let mut samples = Vec::with_capacity(n);
    for k in 0..n {
        let p = d0 + k * frame;
        let mut acc = 0.0;
        for c in 0..channels {
            let v = sample(p + c * width).unwrap_or(0.0);
            acc += if v.is_finite() { v } else { 0.0 };
        }
        samples.push(acc / channels as f32);
    }
    Ok(Audio { rate, samples })
}

/// Frames per second of the loudness-jump curve.
const ENV_RATE: f64 = 100.0;

/// Finds the tempo and first beat of a song.
pub fn analyze(audio: &Audio) -> Result<Song, String> {
    let length = audio.samples.len() as f64 / audio.rate as f64;
    let [bass, mid, treble] = onsets(audio);
    // Tempo from every kind of hit; where the beat falls, from the drums that usually mark it
    // (bass first, then the middle), so hi-hats between beats do not pull it off by half a beat.
    let raw: Vec<f64> = (0..bass.len())
        .map(|i| bass[i] + mid[i] + treble[i])
        .collect();
    // Softened a little, so hits a fraction of a frame apart still line up.
    let env = soften(&raw);
    let beat: Vec<f64> = (0..bass.len())
        .map(|i| 2.0 * bass[i] + mid[i] + 0.5 * treble[i])
        .collect();
    if length < 2.0 || env.len() < (ENV_RATE * 2.0) as usize || env.iter().all(|&v| v <= 0.0) {
        return Err(
            "song is too short or too quiet to find a beat (needs a few seconds of sound)".into(),
        );
    }
    // Self-similarity of the curve at a time shift: high when hits repeat that far apart.
    let ac = |lag: f64| -> f64 {
        let mut s = 0.0;
        let n = env.len() as f64 - lag;
        let mut i = 0usize;
        while (i as f64) < n - 1.0 {
            s += env[i] * at(&env, i as f64 + lag);
            i += 1;
        }
        s / n.max(1.0)
    };
    // Score a beat length by how well the hits repeat at it and its multiples, gently
    // preferring tempos near 120 bpm (where most songs sit) to its halves and doubles.
    let score = |lag: f64| -> f64 {
        let bpm = 60.0 * ENV_RATE / lag;
        let prior = (-0.5 * ((bpm / 120.0).log2() / 0.9).powi(2)).exp();
        let comb: f64 = (1..=4).map(|k| ac(lag * k as f64) / k as f64).sum();
        comb * prior
    };
    let (lo, hi) = (60.0 * ENV_RATE / 200.0, 60.0 * ENV_RATE / 60.0);
    let mut best = (lo, f64::MIN);
    let mut lag = lo;
    while lag <= hi {
        let s = score(lag);
        if s > best.1 {
            best = (lag, s);
        }
        lag += 0.5;
    }
    // Refine around the best coarse lag.
    let (mut fine, mut fs) = best;
    let mut l = best.0 - 0.5;
    while l <= best.0 + 0.5 {
        let s = score(l);
        if s > fs {
            (fine, fs) = (l, s);
        }
        l += 0.02;
    }
    let mut period = fine;
    // Hits a third of the way between the chosen beats but none halfway suggest the real beat
    // is two thirds as long (the chosen one spans three straight hi-hat steps) — or that the
    // hi-hats really are triplets. How the drums are accented settles it: in twos and fours
    // (straight) or in threes (triplets).
    let a1 = ac(period);
    if a1 > 0.0
        && ac(period / 3.0) > 0.6 * a1
        && ac(period / 2.0) < 0.6 * a1
        && period * 2.0 / 3.0 >= lo
    {
        let c = period * 2.0 / 3.0;
        let (mut b, mut bs) = (c, f64::MIN);
        let mut l = c - 0.5;
        while l <= c + 0.5 {
            let s = score(l);
            if s > bs {
                (b, bs) = (l, s);
            }
            l += 0.02;
        }
        if grouping(
            &[&bass, &mid, &treble],
            period / 3.0,
            best_phase(&beat, period / 3.0),
        ) == 2
        {
            period = b;
        }
    }
    // Which of the beat, its double and its half is the beat a listener taps: with a drum kit,
    // the one where bass drum and snare take turns on neighbouring beats (the backbeat).
    // Scored with a gentle pull toward 110 bpm, which settles music without drums.
    let level = |l: f64| {
        let bpm = 60.0 * ENV_RATE / l;
        backbeat(&bass, &mid, l, best_phase(&beat, l)) - 0.2 * (bpm / 110.0).log2().powi(2)
    };
    let mut best = (period, level(period));
    // A twice-as-fast beat must have hits between the current beats nearly as strong as the
    // beats themselves (a snare there), not just soft hi-hats.
    // Hi-hats are measured out: only the bass and middle ranges count here.
    let drums: Vec<f64> = (0..bass.len()).map(|i| 2.0 * bass[i] + mid[i]).collect();
    let between = {
        let p = best_phase(&beat, period);
        let (mut on, mut off, mut t) = (0.0, 0.0, p);
        while t + period / 2.0 < beat.len() as f64 - 1.0 {
            on += peak_near(&drums, t);
            off += peak_near(&drums, t + period / 2.0);
            t += period;
        }
        if on > 0.0 {
            off / on
        } else {
            0.0
        }
    };
    // A half-as-fast beat needs every other beat to differ from the ones between (strong and
    // weak beats), not a steady pulse of equal hits.
    let alternation = {
        let p = best_phase(&beat, period);
        let (mut even, mut odd, mut t, mut k) = (0.0, 0.0, p, 0);
        while t < beat.len() as f64 - 1.0 {
            let v = peak_near(&drums, t);
            if k % 2 == 0 {
                even += v
            } else {
                odd += v
            }
            t += period;
            k += 1;
        }
        if even + odd > 0.0 {
            (even - odd).abs() / (even + odd)
        } else {
            0.0
        }
    };
    for l in [period / 2.0, period * 2.0] {
        let bpm = 60.0 * ENV_RATE / l;
        if (55.0..=210.0).contains(&bpm)
            && (l > period && alternation > 0.2 || l < period && between > 0.7)
        {
            let s = level(l);
            if s > best.1 {
                best = (l, s);
            }
        }
    }
    let period = best.0;
    let ph = (best_phase(&beat, period), 0.0);
    // Refine: take the strongest hit near each predicted beat and fit a straight line
    // (beat number -> time) through them.
    let (mut pts, mut k, mut t) = (Vec::new(), 0usize, ph.0);
    while t < beat.len() as f64 - 1.0 {
        let (a, b) = (
            (t - period * 0.2).max(0.0) as usize,
            ((t + period * 0.2) as usize).min(beat.len() - 1),
        );
        if let Some(i) = (a..=b)
            .max_by(|&i, &j| beat[i].total_cmp(&beat[j]))
            .filter(|&i| beat[i] > 0.0)
        {
            // Sub-frame peak position from the neighbours.
            let (l, c, r) = (
                beat[i.saturating_sub(1)],
                beat[i],
                beat[(i + 1).min(beat.len() - 1)],
            );
            let d = l - 2.0 * c + r;
            let off = if d.abs() > 1e-12 {
                (0.5 * (l - r) / d).clamp(-0.5, 0.5)
            } else {
                0.0
            };
            pts.push((k as f64, i as f64 + off, c));
        }
        k += 1;
        t += period;
    }
    let (mut period, mut phase) = (period, ph.0);
    let wsum: f64 = pts.iter().map(|p| p.2).sum();
    if pts.len() >= 4 && wsum > 0.0 {
        let mk = pts.iter().map(|p| p.2 * p.0).sum::<f64>() / wsum;
        let mt = pts.iter().map(|p| p.2 * p.1).sum::<f64>() / wsum;
        let skk: f64 = pts.iter().map(|p| p.2 * (p.0 - mk).powi(2)).sum();
        let skt: f64 = pts.iter().map(|p| p.2 * (p.0 - mk) * (p.1 - mt)).sum();
        if skk > 0.0 {
            let slope = skt / skk;
            if (slope / period - 1.0).abs() < 0.05 {
                period = slope;
                phase = (mt - slope * mk).rem_euclid(period);
            }
        }
    }
    // A beat a hair before the start is the beat at the very start.
    if period - phase < 3.0 {
        phase = 0.0;
    }
    let tempo = Tempo {
        bpm: 60.0 * ENV_RATE / period,
        first: phase / ENV_RATE,
    };
    // Drum hits: the bass drum's clear peaks that fall on the beat's grid (its halves,
    // quarters or thirds), set exactly onto it; stray rumble between is left out.
    let spb = tempo.spb();
    let hits = hits(&bass)
        .into_iter()
        .filter_map(|(t, s)| {
            let b = (t - tempo.first) / spb;
            [4.0, 3.0]
                .iter()
                .map(|d| ((b * d).round() / d, d))
                .filter(|(g, _)| (b - g).abs() < 0.06)
                .map(|(g, _)| (tempo.first + g * spb, s))
                .next()
        })
        .filter(|&(t, _)| t >= 0.0)
        .collect();
    Ok(Song {
        tempo,
        length,
        hits,
        sections: sections(audio, tempo, length),
    })
}

/// Splits a song into quiet and loud parts. Every bar gets a level (how loud it is, and how
/// loud its high sounds are: a chorus adds cymbals and voices even when it is mixed no louder);
/// the song is then cut where the level really changes, and each cut is set on its beat.
fn sections(audio: &Audio, tempo: Tempo, length: f64) -> Vec<Section> {
    // Running sums of the sound's power, whole and high-pitched (its change from sample to sample).
    let x = &audio.samples;
    let mut pre = Vec::with_capacity(x.len() + 1);
    pre.push([0.0f64; 2]);
    let (mut sum, mut last) = ([0.0f64; 2], 0.0f32);
    for &v in x {
        sum[0] += (v as f64).powi(2);
        sum[1] += ((v - last) as f64).powi(2);
        last = v;
        pre.push(sum);
    }
    let at = |t: f64| ((t * audio.rate as f64).max(0.0) as usize).min(x.len());
    let spb = tempo.spb();
    let bars = ((length - tempo.first) / (4.0 * spb)).round().max(1.0) as usize;
    let beat = |k: f64| tempo.first + k * spb;
    // Level in decibels from beat `a` to beat `b`; near silence counts as 40 dB down.
    let total = pre[x.len()];
    let level = |a: f64, b: f64| -> f64 {
        let (i, j) = (at(beat(a)), at(beat(b)));
        if j <= i {
            return -40.0;
        }
        (0..2)
            .map(|k| {
                let mean = total[k] / x.len().max(1) as f64;
                let p = (pre[j][k] - pre[i][k]) / (j - i) as f64;
                10.0 * (p / mean.max(1e-30)).max(1e-4).log10()
            })
            .sum::<f64>()
            / 2.0
    };
    let v: Vec<f64> = (0..bars)
        .map(|b| level(4.0 * b as f64, 4.0 * b as f64 + 4.0))
        .collect();
    // The cheapest way to cut the bars into level stretches of two bars or more, where each
    // cut must be worth it.
    const CUT: f64 = 12.0;
    let (mut s1, mut s2) = (vec![0.0; bars + 1], vec![0.0; bars + 1]);
    for (i, l) in v.iter().enumerate() {
        s1[i + 1] = s1[i] + l;
        s2[i + 1] = s2[i] + l * l;
    }
    let spread = |a: usize, b: usize| {
        let m = s1[b] - s1[a];
        s2[b] - s2[a] - m * m / (b - a) as f64
    };
    let mut best = vec![(f64::INFINITY, 0usize); bars + 1];
    best[0] = (0.0, 0);
    for b in 1..=bars {
        for a in 0..b {
            if b - a < 2 && bars >= 2 {
                continue;
            }
            let c = best[a].0 + spread(a, b) + CUT;
            if c < best[b].0 {
                best[b] = (c, a);
            }
        }
    }
    let mut cuts = vec![bars];
    while let Some(&b) = cuts.last().filter(|&&b| b > 0) {
        cuts.push(best[b].1);
    }
    cuts.reverse();
    // Bars were counted from the first beat found, which may not be a bar's first: move each
    // cut to the beat where the sound changes most.
    let beats: Vec<usize> = cuts
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let k = 4 * c;
            if i == 0 || i + 1 == cuts.len() {
                return k;
            }
            let up = v[c] + v[(c + 1).min(bars - 1)] > v[c - 1] + v[c.saturating_sub(2)];
            let jump = |k: usize| {
                // The stretch before ends a little early: a drum hit a hair ahead of its
                // beat belongs to what follows.
                let k = k as f64;
                let d = level(k, k + 4.0) - level(k - 4.15, k - 0.15);
                if up {
                    d
                } else {
                    -d
                }
            };
            (k - 3..=k + 3)
                .max_by(|&a, &b| {
                    // Of equals, the one nearest the bar.
                    (jump(a) - 0.01 * a.abs_diff(k) as f64)
                        .total_cmp(&(jump(b) - 0.01 * b.abs_diff(k) as f64))
                })
                .unwrap_or(k)
        })
        .collect();
    let levels: Vec<f64> = beats
        .windows(2)
        .map(|w| level(w[0] as f64, w[1] as f64))
        .collect();
    let (lo, hi) = levels
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &l| {
            (a.min(l), b.max(l))
        });
    let n = levels.len();
    // A song that hardly changes has no quiet part.
    if n < 2 || hi - lo < 1.5 {
        return vec![Section {
            start: 0.0,
            end: length,
            energy: 1.0,
        }];
    }
    (0..n)
        .map(|i| Section {
            start: if i == 0 { 0.0 } else { beat(beats[i] as f64) },
            end: if i + 1 == n {
                length
            } else {
                beat(beats[i + 1] as f64)
            },
            energy: (levels[i] - lo) / (hi - lo),
        })
        .collect()
}

/// A curve softened a little, so hits a fraction of a frame apart still line up.
fn soften(raw: &[f64]) -> Vec<f64> {
    let k = [0.06, 0.24, 0.4, 0.24, 0.06];
    (0..raw.len())
        .map(|i| {
            (0..5)
                .map(|j| k[j] * raw.get((i + j).wrapping_sub(2)).copied().unwrap_or(0.0))
                .sum()
        })
        .collect()
}

/// The clear peaks of a hit curve: louder than what is around them (the second before and
/// after) and the strongest within 0.1 s, with their strength against the song's loud hits.
fn hits(v: &[f64]) -> Vec<(f64, f64)> {
    let n = v.len();
    if n == 0 {
        return Vec::new();
    }
    let w = ENV_RATE as usize;
    let mut pre = vec![0.0; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + v[i];
    }
    let mut sorted: Vec<f64> = v.iter().copied().filter(|&x| x > 0.0).collect();
    sorted.sort_by(f64::total_cmp);
    let loud = sorted.get(sorted.len() * 99 / 100).copied().unwrap_or(0.0);
    if loud <= 0.0 {
        return Vec::new();
    }
    let r = (ENV_RATE * 0.1) as usize;
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (i.saturating_sub(w), (i + w + 1).min(n));
        let local = (pre[b] - pre[a]) / (b - a) as f64;
        let (pa, pb) = (i.saturating_sub(r), (i + r + 1).min(n));
        let top = v[pa..pb].iter().copied().fold(0.0, f64::max);
        if v[i] > 0.4 * loud
            && v[i] > 2.0 * local
            && v[i] >= top
            && out
                .last()
                .is_none_or(|&(t, _): &(f64, f64)| i as f64 / ENV_RATE - t > 0.1)
        {
            out.push((i as f64 / ENV_RATE, (v[i] / loud).min(1.0)));
        }
    }
    out
}

/// Whether hits on a fine grid (`step` frames apart) are accented in twos/fours or in threes:
/// for each pitch band, how much of the variation between steps is explained by the step's
/// place in a repeating group, less what chance alone would explain. Returns 2 or 3.
fn grouping(bands: &[&Vec<f64>], step: f64, phase: f64) -> usize {
    let strength = |v: &[f64], q: usize| -> f64 {
        let mut x = Vec::new();
        let mut t = phase;
        while t < v.len() as f64 - 1.0 {
            x.push(peak_near(v, t));
            t += step;
        }
        let n = x.len();
        if n < 4 * q {
            return 0.0;
        }
        let mean = x.iter().sum::<f64>() / n as f64;
        let total: f64 = x.iter().map(|a| (a - mean).powi(2)).sum();
        if total <= 0.0 {
            return 0.0;
        }
        let mut between = 0.0;
        for r in 0..q {
            let g: Vec<f64> = x.iter().skip(r).step_by(q).copied().collect();
            let m = g.iter().sum::<f64>() / g.len() as f64;
            between += g.len() as f64 * (m - mean).powi(2);
        }
        between / total - (q as f64 - 1.0) / (n as f64 - 1.0)
    };
    let (mut two, mut three) = (0.0, 0.0);
    for v in bands {
        two += [2, 4, 8]
            .map(|q| strength(v, q))
            .into_iter()
            .fold(0.0, f64::max);
        three += [3, 6]
            .map(|q| strength(v, q))
            .into_iter()
            .fold(0.0, f64::max);
    }
    if two > three {
        2
    } else {
        3
    }
}

/// Where a comb of beats `period` apart catches the most hits.
fn best_phase(beat: &[f64], period: f64) -> f64 {
    let mut best = (0.0, f64::MIN);
    let mut p = 0.0;
    while p < period {
        let mut s = 0.0;
        let mut t = p;
        while t < beat.len() as f64 - 1.0 {
            // The strongest hit within a few hundredths of a second, so a tempo that is a
            // hair off does not lose the beat late in the song.
            s += peak_near(beat, t);
            t += period;
        }
        if s > best.1 {
            best = (p, s);
        }
        p += 0.25;
    }
    best.0
}

fn peak_near(v: &[f64], t: f64) -> f64 {
    let (a, b) = (
        (t - 2.0).max(0.0) as usize,
        ((t + 2.0) as usize).min(v.len() - 1),
    );
    v[a..=b.max(a)].iter().cloned().fold(0.0, f64::max)
}

/// How much bass drum and snare take turns on neighbouring beats of this grid: positive when
/// the bass falls as the middle rises from one beat to the next and back (kick, snare, kick,
/// snare), near zero when they move together or not at all.
fn backbeat(bass: &[f64], mid: &[f64], period: f64, phase: f64) -> f64 {
    let (mut b, mut m) = (Vec::new(), Vec::new());
    let mut t = phase;
    while t < bass.len() as f64 - 1.0 {
        b.push(peak_near(bass, t));
        m.push(peak_near(mid, t));
        t += period;
    }
    if b.len() < 8 {
        return 0.0;
    }
    let (db, dm): (Vec<f64>, Vec<f64>) = b
        .windows(2)
        .zip(m.windows(2))
        .map(|(x, y)| (x[1] - x[0], y[1] - y[0]))
        .unzip();
    let n = db.len() as f64;
    let (sb, sm) = (
        (db.iter().map(|x| x * x).sum::<f64>() / n).sqrt(),
        (dm.iter().map(|x| x * x).sum::<f64>() / n).sqrt(),
    );
    if sb < 1e-9 || sm < 1e-9 {
        return 0.0;
    }
    -db.iter().zip(&dm).map(|(x, y)| x * y).sum::<f64>() / (n * sb * sm)
}

/// Linear interpolation into `v` at a fractional index.
fn at(v: &[f64], x: f64) -> f64 {
    let i = x.floor() as usize;
    if i + 1 >= v.len() {
        return v.last().copied().unwrap_or(0.0);
    }
    let f = x - i as f64;
    v[i] * (1.0 - f) + v[i + 1] * f
}

/// How sharply the sound gets louder, ENV_RATE times a second, in three pitch ranges (bass,
/// middle, treble): for each pitch band, how much louder it got since the last moment (steady
/// notes and chords add nothing, hits add a lot), less its local average, scaled to an average of 1.
fn onsets(a: &Audio) -> [Vec<f64>; 3] {
    let hop = (a.rate as f64 / ENV_RATE).max(1.0) as usize;
    let size = if a.rate > 24_000 { 2048 } else { 1024 };
    let x = &a.samples;
    let frames = x.len() / hop;
    let window: Vec<f64> = (0..size)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / size as f64).cos())
        .collect();
    let bins = size / 2;
    let hz = a.rate as f64 / size as f64;
    let band = |k: usize| match k as f64 * hz {
        f if f < 200.0 => 0,
        f if f < 2000.0 => 1,
        _ => 2,
    };
    let mut prev = vec![0.0; bins];
    let mut flux: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::with_capacity(frames));
    let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
    for f in 0..frames {
        let centre = f * hop;
        for i in 0..size {
            let j = (centre + i).checked_sub(size / 2);
            re[i] = j
                .and_then(|j| x.get(j))
                .map(|&v| v as f64 * window[i])
                .unwrap_or(0.0);
            im[i] = 0.0;
        }
        fft(&mut re, &mut im);
        let mut sum = [0.0; 3];
        for k in 1..bins {
            let mag = (1.0 + 100.0 * (re[k] * re[k] + im[k] * im[k]).sqrt()).ln();
            sum[band(k)] += (mag - prev[k]).max(0.0);
            prev[k] = mag;
        }
        for b in 0..3 {
            flux[b].push(if f == 0 { 0.0 } else { sum[b] });
        }
    }
    for v in &mut flux {
        detrend(v);
    }
    flux
}

/// Removes the average over the surrounding ~0.25 s so only clear jumps stay, then scales the
/// curve to an average of 1 (a silent curve stays all zero).
fn detrend(v: &mut [f64]) {
    let n = v.len();
    let w = (ENV_RATE * 0.125) as usize;
    let mut pre = vec![0.0; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + v[i];
    }
    for (i, x) in v.iter_mut().enumerate() {
        let (a, b) = (i.saturating_sub(w), (i + w + 1).min(n));
        *x = (*x - (pre[b] - pre[a]) / (b - a) as f64).max(0.0);
    }
    let mean = v.iter().sum::<f64>() / n.max(1) as f64;
    if mean > 1e-9 {
        v.iter_mut().for_each(|x| *x /= mean);
    }
}

/// In-place radix-2 FFT (length a power of two).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -std::f64::consts::TAU / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                (cr, ci) = (cr * wr - ci * wi, cr * wi + ci * wr);
            }
        }
        len <<= 1;
    }
}
