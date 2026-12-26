import React from 'react';
import { Composition } from 'remotion';
import { Ad, type Props } from './Ad';
export const Root: React.FC = () => <>{(['ar', 'en'] as const).flatMap((lang) => ([['Wide', 1920, 1080], ['Tall', 1080, 1920]] as const).map(([n, width, height]) =>
  <Composition key={lang + n} id={`${n}-${lang}`} component={Ad} durationInFrames={900} fps={30} width={width} height={height} defaultProps={{ lang } satisfies Props} />))}</>;
