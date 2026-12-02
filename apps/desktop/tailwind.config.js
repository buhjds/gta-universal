/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        gta: {
          50: '#f5f0eb',
          100: '#ebe3d9',
          200: '#d6c8b3',
          300: '#bda786',
          400: '#a68d63',
          500: '#94774d',
          600: '#7d613f',
          700: '#664e36',
          800: '#564131',
          900: '#4a382c',
          950: '#271d15',
        },
        dark: {
          bg: '#050914',
          card: '#0A1428',
          border: '#1B2B49',
          hover: '#101D35',
          text: '#F4F6FF',
          muted: '#8795B0',
          accent: '#7028E8',
          accentHover: '#A13CFF',
          orange: '#A13CFF',
          surface: '#080F20',
          elevated: '#101D35',
          blue: '#168BFF',
        }
      },
      fontFamily: {
        sans: ['Inter', 'system-ui', 'sans-serif'],
        display: ['Bebas Neue', 'system-ui', 'sans-serif'],
      },
      animation: {
        'fade-in': 'fadeIn 0.3s ease-out',
        'slide-up': 'slideUp 0.4s ease-out',
        'pulse-slow': 'pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite',
      },
      keyframes: {
        fadeIn: {
          '0%': { opacity: '0' },
          '100%': { opacity: '1' },
        },
        slideUp: {
          '0%': { opacity: '0', transform: 'translateY(10px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
      },
    },
  },
  plugins: [],
}