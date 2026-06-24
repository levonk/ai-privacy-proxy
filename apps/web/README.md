# AI Privacy Proxy - Management UI

Next.js-based management interface for the AI Privacy Proxy service.

## Tech Stack

- **Framework**: Next.js 14 with App Router
- **Language**: TypeScript
- **Styling**: Tailwind CSS
- **UI Components**: shadcn/ui
- **State Management**: Zustand
- **Code Quality**: ESLint + Prettier

## Getting Started

### Prerequisites

- Node.js 18+ 
- npm or pnpm

### Installation

```bash
cd apps/web
npm install
```

### Environment Setup

Copy the example environment file:

```bash
cp .env.example .env.local
```

Configure the API endpoint in `.env.local`:

```env
NEXT_PUBLIC_API_URL=http://localhost:8080
```

### Development

```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) in your browser.

### Build

```bash
npm run build
```

### Type Checking

```bash
npm run typecheck
```

### Linting

```bash
npm run lint
```

### Formatting

```bash
npm run format
```

## Project Structure

```
src/
├── app/              # Next.js App Router pages
│   ├── layout.tsx    # Root layout
│   ├── page.tsx      # Home page
│   ├── configuration/ # Configuration page
│   └── analytics/    # Analytics page
├── components/       # React components
│   ├── layout/       # Layout components (Header, Footer, Sidebar)
│   └── ErrorBoundary.tsx
├── lib/              # Utilities and API client
│   ├── api.ts        # API client
│   ├── store.ts      # Zustand store
│   └── utils.ts      # Utility functions
└── hooks/            # Custom React hooks
```

## Features

- Configuration management for privacy rules
- Real-time analytics dashboard
- PII detection and transformation monitoring
- Responsive design with Tailwind CSS
- Type-safe API communication
- Error boundary for graceful error handling

## API Integration

The UI communicates with the Rust backend via the API client in `src/lib/api.ts`. Configure the backend URL in `.env.local`.

## License

AGPL 3.0
