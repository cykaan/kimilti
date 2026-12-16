# SPDX-License-Identifier: MIT OR Apache-2.0
# kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
"""Makes the sample songs in examples/ and tests/data/ from scratch (synthesised drums, bass
and a chord pad), so every sound in this repository is the project's own.

    python3 tools/make_songs.py        (needs numpy; ffmpeg for the MP3s)
"""
import subprocess, wave, os
import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = np.random.default_rng(7)


def kick(sr):
    t = np.arange(int(0.35 * sr)) / sr
    f = 50 + 90 * np.exp(-t * 30)
    return np.sin(2 * np.pi * np.cumsum(f) / sr) * np.exp(-t * 9)


def snare(sr):
    t = np.arange(int(0.22 * sr)) / sr
    return (0.6 * rng.standard_normal(t.size) + 0.4 * np.sin(2 * np.pi * 190 * t)) * np.exp(-t * 18)


def hat(sr):
    t = np.arange(int(0.05 * sr)) / sr
    n = rng.standard_normal(t.size)
    return np.diff(n, prepend=0) * np.exp(-t * 80) * 0.5


def tone(sr, f, dur, amp):
    t = np.arange(int(dur * sr)) / sr
    env = np.minimum(1, t * 40) * np.exp(-t * 2.5)
    return amp * env * (np.sin(2 * np.pi * f * t) + 0.3 * np.sin(4 * np.pi * f * t))


def song(bpm, first, length, sr, stereo=False, swing=0.0):
    n = int(length * sr)
    out = np.zeros(n)
    spb = 60.0 / bpm

    def put(x, at, g=1.0):
        i = int(at * sr)
        if 0 <= i < n:
            k = min(x.size, n - i)
            out[i:i + k] += g * x[:k]

    roots = [110.0, 87.31, 130.81, 98.0]  # A, F, C, G
    beat = 0
    t = first
    while t < length:
        bar_pos = beat % 4
        put(kick(sr), t, 1.0 if bar_pos in (0, 2) else 0.0)
        if bar_pos in (1, 3):
            put(snare(sr), t, 0.8)
        put(hat(sr), t, 0.6)
        put(hat(sr), t + spb * (0.5 + swing), 0.35)
        root = roots[(beat // 4) % 4]
        put(tone(sr, root, spb * 0.9, 0.35), t)
        if bar_pos == 0:
            for m in (1.0, 1.26, 1.5):
                put(tone(sr, root * 2 * m, spb * 3.5, 0.08), t)
        beat += 1
        t = first + beat * spb
    out /= np.max(np.abs(out)) * 1.1
    if stereo:
        return np.stack([out, np.roll(out, int(0.0004 * sr))], 1)
    return out[:, None]


def song_with_chorus(bpm, first, sr, plan):
    """plan: (bars, full) for each part; a full part has the whole kit and louder chords."""
    spb = 60.0 / bpm
    n = int((first + 4 * spb * sum(b for b, _ in plan) + 0.5) * sr)
    out = np.zeros(n)

    def put(x, at, g=1.0):
        i = int(at * sr)
        k = min(x.size, n - i)
        out[i:i + k] += g * x[:k]

    roots = [110.0, 87.31, 130.81, 98.0]
    bar = 0
    for bars, full in plan:
        for _ in range(bars):
            t = first + 4 * bar * spb
            root = roots[bar % 4]
            for m in (1.0, 1.26, 1.5):
                put(tone(sr, root * 2 * m, spb * 3.9, 0.16 if full else 0.08), t)
            for b in range(4):
                put(kick(sr), t + b * spb, (1.0 if b % 2 == 0 else 0.0) * (1.0 if full else 0.45))
                if b % 2:
                    put(snare(sr), t + b * spb, 0.8 if full else 0.2)
                if full:
                    put(hat(sr), t + b * spb, 0.7)
                    put(hat(sr), t + (b + 0.5) * spb, 0.5)
                put(tone(sr, root, spb * 0.9, 0.35 if full else 0.2), t + b * spb)
            bar += 1
    return (out / (np.max(np.abs(out)) * 1.1))[:, None]


def write_wav(path, x, sr):
    with wave.open(path, 'wb') as w:
        w.setnchannels(x.shape[1]); w.setsampwidth(2); w.setframerate(sr)
        w.writeframes((x * 32767).astype('<i2').tobytes())


def write_mp3(path, x, sr, kbps):
    tmp = path + '.tmp.wav'
    write_wav(tmp, x, sr)
    subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-i', tmp, '-map_metadata', '-1',
                    '-c:a', 'libmp3lame', '-b:a', f'{kbps}k', path], check=True)
    os.remove(tmp)


if __name__ == '__main__':
    write_wav(f'{ROOT}/examples/ornek_sarki.wav', song(124, 0.24, 8.0, 22050), 22050)
    write_mp3(f'{ROOT}/examples/ritim_sarki.mp3', song(131, 0.36, 8.0, 22050), 22050, 96)
    # test: 12 s of a stereo rock beat at 96 bpm, first beat at 0.35 s, 64 kbps
    write_mp3(f'{ROOT}/tests/data/rock_96bpm.mp3', song(96, 0.35, 12.0, 44100, stereo=True), 44100, 64)
    # quiet (4 bars), chorus (4), quiet (2), chorus (4) at 120 bpm
    write_mp3(f'{ROOT}/examples/nakaratli_sarki.mp3',
              song_with_chorus(120, 0.2, 22050, [(4, False), (4, True), (2, False), (4, True)]), 22050, 64)
    print('songs written')
