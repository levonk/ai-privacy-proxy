import { useState, useEffect } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { getExampleConfigurations, loadExampleConfiguration } from '@/lib/config-api';

interface ExampleConfig {
  name: string;
  description: string;
  category: string;
  tags: string[];
}

interface ExampleLoaderProps {
  onLoad: (config: any) => void;
}

export function ExampleLoader({ onLoad }: ExampleLoaderProps) {
  const [examples, setExamples] = useState<ExampleConfig[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selectedCategory, setSelectedCategory] = useState<string>('all');

  useEffect(() => {
    loadExamples();
  }, []);

  const loadExamples = async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await getExampleConfigurations();
      if (result.success && result.data) {
        setExamples(result.data);
      } else {
        setError(result.error?.message || 'Failed to load examples');
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load examples');
    } finally {
      setLoading(false);
    }
  };

  const handleLoadExample = async (exampleName: string) => {
    setLoading(true);
    setError(null);
    try {
      const result = await loadExampleConfiguration(exampleName);
      if (result.success && result.data) {
        onLoad(result.data);
      } else {
        setError(result.error?.message || 'Failed to load example');
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load example');
    } finally {
      setLoading(false);
    }
  };

  const categories = ['all', ...Array.from(new Set(examples.map((e) => e.category)))];
  const filteredExamples =
    selectedCategory === 'all'
      ? examples
      : examples.filter((e) => e.category === selectedCategory);

  if (loading && examples.length === 0) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>Example Configurations</CardTitle>
          <CardDescription>Loading examples...</CardDescription>
        </CardHeader>
        <CardContent>
          <div className="flex items-center justify-center py-8">
            <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-gray-900"></div>
          </div>
        </CardContent>
      </Card>
    );
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Example Configurations</CardTitle>
        <CardDescription>Load pre-configured examples to get started quickly</CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        {error && (
          <div className="p-3 bg-destructive/10 border border-destructive/20 rounded-md">
            <p className="text-sm text-destructive">{error}</p>
            <Button variant="outline" size="sm" onClick={loadExamples} className="mt-2">
              Retry
            </Button>
          </div>
        )}

        <div className="flex flex-wrap gap-2">
          {categories.map((category) => (
            <Badge
              key={category}
              variant={selectedCategory === category ? 'default' : 'outline'}
              className="cursor-pointer"
              onClick={() => setSelectedCategory(category)}
            >
              {category.charAt(0).toUpperCase() + category.slice(1)}
            </Badge>
          ))}
        </div>

        <div className="space-y-3">
          {filteredExamples.length === 0 ? (
            <p className="text-sm text-muted-foreground">No examples found.</p>
          ) : (
            filteredExamples.map((example) => (
              <div
                key={example.name}
                className="p-4 border rounded-lg hover:bg-accent transition-colors"
              >
                <div className="flex items-start justify-between mb-2">
                  <div>
                    <h4 className="font-semibold">{example.name}</h4>
                    <p className="text-sm text-muted-foreground">{example.description}</p>
                  </div>
                  <Button
                    size="sm"
                    onClick={() => handleLoadExample(example.name)}
                    disabled={loading}
                  >
                    Load
                  </Button>
                </div>
                <div className="flex items-center gap-2 mt-2">
                  <Badge variant="secondary" className="text-xs">
                    {example.category}
                  </Badge>
                  {example.tags.map((tag) => (
                    <Badge key={tag} variant="outline" className="text-xs">
                      {tag}
                    </Badge>
                  ))}
                </div>
              </div>
            ))
          )}
        </div>
      </CardContent>
    </Card>
  );
}
