/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        /* Axiom/Shadcn UI colors */
        border: 'hsl(var(--border))',
        input: 'hsl(var(--input))',
        ring: 'hsl(var(--ring))',
        background: 'hsl(var(--background))',
        foreground: 'hsl(var(--foreground))',
        titlebar: {
          DEFAULT: 'hsl(var(--titlebar))',
          foreground: 'hsl(var(--titlebar-foreground))',
        },
        primary: {
          DEFAULT: 'hsl(var(--primary))',
          foreground: 'hsl(var(--primary-foreground))',
        },
        secondary: {
          DEFAULT: 'hsl(var(--secondary))',
          foreground: 'hsl(var(--secondary-foreground))',
        },
        destructive: {
          DEFAULT: 'hsl(var(--destructive))',
          foreground: 'hsl(var(--destructive-foreground))',
        },
        muted: {
          DEFAULT: 'hsl(var(--muted))',
          foreground: 'hsl(var(--muted-foreground))',
        },
        accent: {
          DEFAULT: 'hsl(var(--accent))',
          foreground: 'hsl(var(--accent-foreground))',
        },
        popover: {
          DEFAULT: 'hsl(var(--popover))',
          foreground: 'hsl(var(--popover-foreground))',
        },
        card: {
          DEFAULT: 'hsl(var(--card))',
          foreground: 'hsl(var(--card-foreground))',
        },

        /* Onyx custom colors */
        'background-tint-00': 'var(--background-tint-00, #ffffff)',
        'background-tint-01': 'var(--background-tint-01, #fafafa)',
        'background-tint-02': 'var(--background-tint-02, #f5f5f5)',
        'background-tint-03': 'var(--background-tint-03, #eeeeee)',
        'background-tint-04': 'var(--background-tint-04, #e6e6e6)',
        'background-neutral-01': 'var(--background-neutral-01, #fafafa)',
        'background-neutral-02': 'var(--background-neutral-02, #f5f5f5)',

        'border-01': 'var(--border-01, #e6e6e6)',
        'border-02': 'var(--border-02, #cccccc)',
        'border-03': 'var(--border-03, #999999)',

        'text-01': 'var(--text-01, #000000)',
        'text-02': 'var(--text-02, #333333)',
        'text-03': 'var(--text-03, #666666)',
        'text-04': 'var(--text-04, #999999)',
        'text-05': 'var(--text-05, #cccccc)',

        'stroke-text-04': 'var(--stroke-text-04, #999999)',

        'surface-elevated': 'var(--surface-elevated, #ffffff)',
        'surface-overlay': 'var(--surface-overlay, #fafafa)',

        /* Action colors */
        'action-link-01': 'var(--action-link-01, #e7effc)',
        'action-link-02': 'var(--action-link-02, #cddfff)',
        'action-link-03': 'var(--action-link-03, #9bbeff)',
        'action-link-04': 'var(--action-link-04, #508afb)',
        'action-link-05': 'var(--action-link-05, #286df8)',
        'action-link-06': 'var(--action-link-06, #3363c3)',
        'action-danger-01': 'var(--action-danger-01, #fceae7)',
        'action-danger-02': 'var(--action-danger-02, #fed2cc)',
        'action-danger-03': 'var(--action-danger-03, #f8a59b)',
        'action-danger-04': 'var(--action-danger-04, #e8594e)',
        'action-danger-05': 'var(--action-danger-05, #dc2626)',
        'action-danger-06': 'var(--action-danger-06, #b02b27)',

        /* Status colors */
        'status-success-01': 'var(--status-success-01, #e6f2e7)',
        'status-success-02': 'var(--status-success-02, #c9e8cc)',
        'status-success-05': 'var(--status-success-05, #00a43f)',
        'status-info-01': 'var(--status-info-01, #e7effc)',
        'status-info-02': 'var(--status-info-02, #cddfff)',
        'status-info-05': 'var(--status-info-05, #286df8)',
        'status-warning-01': 'var(--status-warning-01, #fbeae4)',
        'status-warning-02': 'var(--status-warning-02, #fcd4c5)',
        'status-warning-05': 'var(--status-warning-05, #ec5b13)',
        'status-error-01': 'var(--status-error-01, #fceae7)',
        'status-error-02': 'var(--status-error-02, #fed2cc)',
        'status-error-05': 'var(--status-error-05, #dc2626)',

        /* Stroke colors */
        'stroke-action-link-05': 'var(--action-link-05, #286df8)',
        'stroke-status-error-05': 'var(--status-error-05, #dc2626)',
        'stroke-text-01': 'var(--text-01, #000000)',
        'stroke-text-02': 'var(--text-02, #333333)',
        'stroke-text-03': 'var(--text-03, #666666)',

        /* Common Onyx color mappings */
        'grey-00': '#ffffff',
        'grey-02': '#fafafa',
        'grey-04': '#f5f5f5',
        'grey-06': '#f0f0f0',
        'grey-08': '#ebebeb',
        'grey-10': '#e6e6e6',
        'grey-20': '#cccccc',
        'grey-30': '#b2b2b2',
        'grey-40': '#a4a4a4',
        'grey-50': '#808080',
        'grey-60': '#555555',
        'grey-70': '#4d4d4d',
        'grey-75': '#404040',
        'grey-80': '#333333',
        'grey-85': '#262626',
        'grey-90': '#1a1a1a',
        'grey-92': '#141414',
        'grey-94': '#0f0f0f',
        'grey-96': '#0a0a0a',
        'grey-98': '#050505',
        'grey-100': '#000000',
      },
      borderRadius: {
        lg: 'var(--radius)',
        md: 'calc(var(--radius) - 2px)',
        sm: 'calc(var(--radius) - 4px)',
        /* Onyx custom radius */
        16: '1rem',
        12: '0.75rem',
        10: '0.625rem',
        8: '0.5rem',
        6: '0.375rem',
        4: '0.25rem',
        3: '0.1875rem',
        2: '0.125rem',
        1: '0.0625rem',
        full: '9999px',
      },
      spacing: {
        18: '4.5rem',
        22: '5.5rem',
      },
    },
  },
  plugins: [],
}
