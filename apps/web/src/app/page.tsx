'use client';

import ErrorBoundary from '@/components/ErrorBoundary';

export default function Home() {
  return (
    <ErrorBoundary>
      <main className="flex min-h-screen flex-col items-center justify-center p-24">
        <div className="z-10 max-w-5xl w-full items-center justify-center font-mono text-sm">
          <h1 className="text-4xl font-bold mb-4">AI Privacy Proxy</h1>
          <p className="text-lg mb-8">Multi-stage PII detection and transformation service</p>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="border p-4 rounded">
              <h2 className="text-xl font-semibold mb-2">Rust Proxy Service</h2>
              <p className="text-gray-600">High-performance PII detection and transformation using Candle</p>
            </div>
            <div className="border p-4 rounded">
              <h2 className="text-xl font-semibold mb-2">Management UI</h2>
              <p className="text-gray-600">Configure privacy rules and view analytics</p>
            </div>
          </div>
        </div>
      </main>
    </ErrorBoundary>
  );
}