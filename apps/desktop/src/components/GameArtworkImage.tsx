import { useState } from 'react';
import { getArtwork } from '../artwork';

interface GameArtworkImageProps {
  gameId: string;
  variant?: 'cover' | 'header' | 'hero';
  className?: string;
  imgClassName?: string;
}

export function GameArtworkImage({
  gameId,
  variant = 'cover',
  className = '',
  imgClassName = '',
}: GameArtworkImageProps) {
  const art = getArtwork(gameId);
  const src = variant === 'cover' ? art.cover : variant === 'header' ? art.header : art.hero;
  const [loaded, setLoaded] = useState(false);
  const [failed, setFailed] = useState(false);

  const gradientStyle = {
    background: `linear-gradient(135deg, ${art.gradientFrom}, ${art.gradientTo})`,
  };

  if (!src || failed) {
    return (
      <div
        className={`relative flex items-center justify-center overflow-hidden ${className}`}
        style={gradientStyle}
      >
        <div className="absolute inset-0 opacity-10">
          <div
            className="absolute -top-10 -right-10 w-40 h-40 rounded-full blur-2xl"
            style={{ backgroundColor: art.accentColor }}
          />
        </div>
        <span
          className="relative z-10 font-display text-lg px-3 text-center opacity-80"
          style={{ color: art.accentColor }}
        >
          {art.title}
        </span>
      </div>
    );
  }

  return (
    <div className={`relative overflow-hidden ${className}`} style={gradientStyle}>
      <img
        src={src}
        alt={art.title}
        loading="lazy"
        decoding="async"
        onLoad={() => setLoaded(true)}
        onError={() => setFailed(true)}
        className={`w-full h-full object-cover transition-opacity duration-300 ${
          loaded ? 'opacity-100' : 'opacity-0'
        } ${imgClassName}`}
      />
    </div>
  );
}