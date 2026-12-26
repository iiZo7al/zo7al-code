// The Zo7al Code ad: one request, from the words to the finished page, in the real app. Thirty seconds, cut on the beat (120 a minute, 15 frames).
import React from 'react';
import { AbsoluteFill, Easing, Img, continueRender, delayRender, interpolate, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';

export type Props = { lang: 'ar' | 'en' };
const T = {
  ar: { ask: 'سوي صفحة منيو بنفس شكل الموقع، وحط رابطها في الرئيسية', a: 'يستأذنك قبل ما يعدّل', b: 'كل سطر تغيّر قدامك', c: 'والنتيجة بجنب المحادثة', d: 'ووافق من جوالك', e: 'بحسابك أو بمفتاحك', free: 'مجاني، وعربي كامل', read: 'طلبت، وهو يبرمج' },
  en: { ask: 'Make a menu page that matches the site, and link it from the home page', a: 'It asks before it edits', b: 'Every changed line in front of you', c: 'The result beside the chat', d: 'Approve from your phone', e: 'Your account or your key', free: 'Free, in Arabic and English', read: 'You ask. It codes.' },
};
const CUT = { drop: 75, answer: 210, changes: 285, site: 405, menu: 466, phone: 540, tap: 604, logos: 690, end: 780 };
const ORANGE = '#ff7a00', INK = '#0d0d0f';
const out = Easing.bezier(0.16, 1, 0.3, 1), both = Easing.bezier(0.7, 0, 0.2, 1);
const go = (f: number, a: number, b: number, from = 0, to = 1, easing = out) => interpolate(f, [a, b], [from, to], { extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing });

const fonts = delayRender('fonts');
if (typeof document !== 'undefined') Promise.all([
  new FontFace('Ar', `url(${staticFile('arabic-font.otf')})`, { unicodeRange: 'U+0600-06FF, U+0750-077F, U+FB50-FDFF, U+FE70-FEFF' }).load(),
  new FontFace('Geist', `url(${staticFile('geist.woff2')})`, { weight: '100 900' }).load(),
]).then((l) => { l.forEach((x) => document.fonts.add(x)); continueRender(fonts); });

/** Which picture of the app is on: numbers are frames of the filmed chat, names are stills of the same run. */
function picture(f: number, ar: boolean): string {
  const c = ar ? { read: 170, card: 174, held: 200, gone: 207, talk: 237, last: 272 } : { read: 171, card: 177, held: 201, gone: 208, talk: 235, last: 275 };
  const film = (a: number, b: number, x: number, y: number) => `${Math.round(interpolate(f, [a, b], [x, y], { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' }))}.jpg`;
  if (f < 96) return film(75, 96, 130, 150);
  if (f < 112) return `${c.read}.jpg`;
  if (f < 194) return film(112, 193, c.card, c.held);
  if (f < 206) return film(194, 206, c.held + 3, c.gone + 5);
  if (f < CUT.changes) return film(206, 268, c.talk, c.last);
  if (f < CUT.site) return 'changes.png';
  if (f < CUT.menu) return 'site.png';
  if (f < CUT.phone) return 'menu.png';
  return 'from-phone.png';
}

/** Where the camera looks in the window (1360 x 850, as in Arabic; English is its mirror) and how much of its width it takes in. */
const LOOK: [number, number, number, number][] = [ // frame, x, y, width
  [75, 680, 425, 1360], [104, 640, 300, 900], [150, 560, 385, 840], [180, 720, 480, 560], [191, 720, 470, 565], [207, 640, 290, 640], [284, 610, 320, 700],
  [304, 230, 250, 520], [404, 230, 470, 560], [430, 300, 330, 800], [470, 260, 300, 620], [539, 240, 420, 620], [570, 680, 425, 1360],
];
function useLook(f: number, ar: boolean, w: number, h: number) {
  const at = (k: 1 | 2 | 3) => interpolate(f, LOOK.map((l) => l[0]), LOOK.map((l) => l[k]), { extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: both });
  const width = Math.min(at(3), 1360, 850 * w / h), z = w / width, half = width / 2, tall = h / z / 2; const x = ar ? at(1) : 1360 - at(1);
  const cx = Math.min(1360 - half, Math.max(half, x)), cy = Math.min(850 - tall, Math.max(tall, at(2)));
  return { z, left: w / 2 - cx * z, top: h / 2 - cy * z };
}

/** A press: a ring that closes on the button and a short flash. */
function Press({ f, at, x, y, s = 1 }: { f: number; at: number; x: number; y: number; s?: number }) {
  if (f < at - 16 || f > at + 14) return null;
  const r = f < at ? go(f, at - 16, at, 74, 30) : go(f, at, at + 14, 30, 92), o = f < at ? go(f, at - 16, at - 8) : go(f, at, at + 14, 1, 0);
  return <div style={{ position: 'absolute', left: x - r * s, top: y - r * s, width: r * 2 * s, height: r * 2 * s, borderRadius: '50%', border: `${6 * s}px solid ${ORANGE}`, background: `rgba(255,122,0,${f < at ? 0.12 : 0.3})`, opacity: o }} />;
}

function Words({ text, f, from, to, size, color = '#fff', center }: { text: string; f: number; from: number; to: number; size: number; color?: string; center?: boolean }) {
  if (f < from || f >= to) return null;
  return <div style={{ position: 'absolute', inset: 0, display: 'flex', flexWrap: 'wrap', alignContent: 'center', justifyContent: center ? 'center' : 'flex-start', gap: `0 ${size * 0.26}px`, fontSize: size, fontWeight: 720, lineHeight: 1.28, color, opacity: go(f, to - 7, to - 1, 1, 0) }}>
    {text.split(' ').map((w, i) => <span key={i} style={{ transform: `translateY(${go(f, from + i * 3, from + 16 + i * 3, size * 0.7, 0)}px)`, opacity: go(f, from + i * 3, from + 8 + i * 3), whiteSpace: 'nowrap' }}>{w}</span>)}
  </div>;
}

const Logo = ({ name, size }: { name: string; size: number }) => <Img src={staticFile(`logos/${name}.svg`)} style={{ width: size, height: size, filter: 'brightness(0) invert(1)' }} />;
const SERVICES = [['openai', 'ChatGPT'], ['claudecode', 'Claude Code'], ['gemini', 'Gemini'], ['githubcopilot', 'Copilot'], ['deepseek', 'DeepSeek'], ['openrouter', 'OpenRouter'], ['xai', 'xAI'], ['ollama', 'Ollama']];

export const Ad: React.FC<Props> = ({ lang }) => {
  const f = useCurrentFrame(), { width: W, height: H } = useVideoConfig(), ar = lang === 'ar', tall = H > W, t = T[lang];
  const stage = tall ? { w: 984, h: 1180, x: 48, y: 560 } : { w: 1220, h: 900, x: ar ? 60 : 640, y: 90 }, words = tall ? { x: 60, y: 170, w: 960, h: 360 } : { x: ar ? 1340 : 70, y: 240, w: 510, h: 600 };
  const look = useLook(f, ar, stage.w, stage.h), cap = tall ? 104 : 84;
  const typed = Math.round(interpolate(f, [6, 62], [0, t.ask.length], { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' }));
  const inPhone = go(f, CUT.phone, CUT.phone + 26), px = 390, ps = tall ? 1.9 : 1.5, phone = { w: px * ps, h: 844 * ps }, pic = picture(f, ar);
  const phoneX = tall ? (W - phone.w) / 2 : stage.x + (stage.w - phone.w) / 2, phoneY = tall ? 560 : 100;
  const wipe = (at: number) => { const p = go(f, at - 9, at + 9, -1, 1, Easing.inOut(Easing.cubic)); return Math.abs(p) < 1 ? <AbsoluteFill style={{ background: ORANGE, transform: `translateX(${p * 100 * (ar ? 1 : -1)}%)` }} /> : null; };
  return <AbsoluteFill dir={ar ? 'rtl' : 'ltr'} style={{ background: INK, fontFamily: 'Ar, Geist, sans-serif', overflow: 'hidden' }}>
    {f < CUT.drop + 12 && <div style={{ position: 'absolute', left: tall ? 70 : 190, right: tall ? 70 : 190, top: 0, bottom: 0, display: 'flex', alignItems: 'center', opacity: go(f, CUT.drop, CUT.drop + 10, 1, 0), transform: `scale(${go(f, CUT.drop - 2, CUT.drop + 12, 1, 0.8, both)})` }}>
      <p style={{ margin: 0, width: '100%', color: '#fff', fontSize: tall ? 116 : 122, fontWeight: 700, lineHeight: 1.36 }}>{t.ask.slice(0, typed)}<span style={{ display: 'inline-block', width: 12, height: '0.95em', marginInlineStart: 10, verticalAlign: '-0.12em', background: ORANGE, opacity: typed < t.ask.length || f % 16 < 9 ? 1 : 0 }} /></p>
    </div>}

    {f >= CUT.drop && f < CUT.logos && <>
      <div style={{ position: 'absolute', left: stage.x, top: stage.y, width: stage.w, height: stage.h, borderRadius: 26, overflow: 'hidden', background: '#161616', boxShadow: '0 0 0 2px #35353a', opacity: go(f, CUT.drop, CUT.drop + 10) * (1 - 0.72 * inPhone), transform: `translateY(${go(f, CUT.drop, CUT.drop + 24, 260, 0)}px) scale(${1 - 0.06 * inPhone})` }}>
        <Img src={staticFile(`${lang}/${pic}`)} style={{ position: 'absolute', left: look.left, top: look.top, width: 1360 * look.z, height: 850 * look.z, maxWidth: 'none' }} />
        <div style={{ position: 'absolute', left: look.left, top: look.top }}>
          <Press f={f} at={188} x={(ar ? 882.3 : 479.6) * look.z} y={547.3 * look.z} />
          <Press f={f} at={CUT.menu} x={(ar ? 370 : 990) * look.z} y={367 * look.z} />
        </div>
      </div>
      <div style={{ position: 'absolute', left: words.x, top: words.y, width: words.w, height: words.h }}>
        <Words text={t.read} f={f} from={CUT.drop + 6} to={120} size={cap} /><Words text={t.a} f={f} from={120} to={CUT.answer} size={cap} /><Words text={t.read} f={f} from={CUT.answer} to={CUT.changes} size={cap} />
        <Words text={t.b} f={f} from={CUT.changes} to={CUT.site} size={cap} /><Words text={t.c} f={f} from={CUT.site} to={CUT.phone} size={cap} /><Words text={t.d} f={f} from={CUT.phone} to={CUT.logos + 8} size={cap} />
      </div>
      {f >= CUT.phone && <div style={{ position: 'absolute', left: phoneX, top: phoneY + (1 - inPhone) * H, width: phone.w, height: phone.h, borderRadius: 74, overflow: 'hidden', background: '#000', boxShadow: '0 0 0 12px #000, 0 0 0 14px #4a4a50, 0 50px 120px #000' }}>
        <Img src={staticFile(`${lang}/phone-ask.png`)} style={{ position: 'absolute', width: '100%', height: '100%' }} />
        <Img src={staticFile(`${lang}/phone-done.png`)} style={{ position: 'absolute', width: '100%', height: '100%', opacity: go(f, CUT.tap + 3, CUT.tap + 12) }} />
        <Press f={f} at={CUT.tap} x={(ar ? 110 : 280) * ps} y={363 * ps} s={ps} />
      </div>}
    </>}

    {f >= CUT.logos && f < CUT.end && <AbsoluteFill style={{ padding: tall ? '0 80px' : '0 150px', justifyContent: 'center' }}>
      <div style={{ position: 'relative', height: tall ? 330 : 210 }}><Words text={t.e} f={f} from={CUT.logos + 2} to={CUT.end + 8} size={tall ? 118 : 124} /></div>
      <div dir="ltr" style={{ display: 'grid', gridTemplateColumns: `repeat(${tall ? 2 : 4}, 1fr)`, gap: tall ? '58px 30px' : '70px 40px', marginTop: tall ? 70 : 60, direction: ar ? 'rtl' : 'ltr' }}>
        {SERVICES.map(([n, label], i) => <div key={n} style={{ display: 'flex', alignItems: 'center', gap: 24, color: '#fff', fontSize: tall ? 47 : 46, fontWeight: 600, opacity: go(f, 700 + i * 4, 712 + i * 4), transform: `translateY(${go(f, 700 + i * 4, 722 + i * 4, 50, 0)}px)` }}><Logo name={n} size={tall ? 66 : 62} /><span dir="ltr">{label}</span></div>)}
      </div>
    </AbsoluteFill>}

    {f >= CUT.end && <AbsoluteFill style={{ background: ORANGE, color: INK, alignItems: 'center', justifyContent: 'center', textAlign: 'center' }}>
      <Img src={staticFile('mark.webp')} style={{ height: tall ? 330 : 272, filter: 'brightness(0)', transform: `scale(${go(f, CUT.end, CUT.end + 22, 1.7, 1)})` }} />
      <div dir="ltr" style={{ fontSize: tall ? 158 : 168, fontWeight: 780, letterSpacing: '-0.045em', lineHeight: 1.2, opacity: go(f, 788, 798), transform: `translateY(${go(f, 788, 808, 60, 0)}px)` }}>Zo7al Code</div>
      <div style={{ fontSize: tall ? 66 : 62, fontWeight: 680, marginTop: 6, opacity: go(f, 798, 808), transform: `translateY(${go(f, 798, 818, 40, 0)}px)` }}>{t.free}</div>
      <div dir="ltr" style={{ fontSize: tall ? 43 : 42, fontWeight: 560, marginTop: tall ? 60 : 38, lineHeight: 1.5, opacity: go(f, 812, 824) }}>Windows, Mac, Linux, Android, iPhone</div>
      <div dir="ltr" style={{ fontSize: tall ? 50 : 46, fontWeight: 720, marginTop: tall ? 44 : 26, padding: '16px 34px', borderRadius: 18, background: INK, color: '#fff', opacity: go(f, 824, 836), transform: `translateY(${go(f, 824, 842, 30, 0)}px)` }}>zo7al.is-a.dev/code</div>
    </AbsoluteFill>}
    {wipe(CUT.logos)}{f < CUT.end && wipe(CUT.end)}
  </AbsoluteFill>;
};
