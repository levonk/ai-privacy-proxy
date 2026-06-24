interface CacheEntry<T> {
  data: T;
  timestamp: number;
  ttl: number;
}

class AnalyticsCache {
  private cache: Map<string, CacheEntry<any>> = new Map();
  private defaultTTL = 30000; // 30 seconds default TTL

  set<T>(key: string, data: T, ttl?: number): void {
    const entry: CacheEntry<T> = {
      data,
      timestamp: Date.now(),
      ttl: ttl || this.defaultTTL,
    };
    this.cache.set(key, entry);
  }

  get<T>(key: string): T | null {
    const entry = this.cache.get(key);
    if (!entry) {
      return null;
    }

    const now = Date.now();
    if (now - entry.timestamp > entry.ttl) {
      this.cache.delete(key);
      return null;
    }

    return entry.data as T;
  }

  has(key: string): boolean {
    return this.get(key) !== null;
  }

  clear(): void {
    this.cache.clear();
  }

  delete(key: string): void {
    this.cache.delete(key);
  }

  // Clear expired entries
  cleanup(): void {
    const now = Date.now();
    for (const [key, entry] of this.cache.entries()) {
      if (now - entry.timestamp > entry.ttl) {
        this.cache.delete(key);
      }
    }
  }
}

// Singleton instance
export const analyticsCache = new AnalyticsCache();

// Cache key generators
export const cacheKeys = {
  stats: (timeRange: string) => `stats:${timeRange}`,
  detection: (timeRange: string) => `detection:${timeRange}`,
  transform: (timeRange: string) => `transform:${timeRange}`,
  performance: (timeRange: string) => `performance:${timeRange}`,
  piiBreakdown: (timeRange: string) => `pii-breakdown:${timeRange}`,
  confidence: (timeRange: string) => `confidence:${timeRange}`,
  compliance: () => 'compliance',
};
