interface PIIEntity {
  type: string;
  text: string;
  start: number;
  end: number;
  confidence: number;
}

interface DetectionResponse {
  entities: PIIEntity[];
  confidence: number;
}

interface TransformRequest {
  text: string;
  mode: string;
  entities: PIIEntity[];
}

interface TransformResponse {
  transformed_text: string;
  stats: {
    total_entities: number;
    transformed_count: number;
    skipped_count: number;
  };
}

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

export async function detectPII(text: string): Promise<DetectionResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/detect`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ text }),
    });

    if (!response.ok) {
      throw new Error(`Detection failed: ${response.statusText}`);
    }

    return await response.json();
  } catch (error) {
    console.error('PII detection error:', error);
    return { entities: [], confidence: 0 };
  }
}

export async function transformText(
  text: string,
  mode: string,
  entities: PIIEntity[]
): Promise<TransformResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/transform`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        text,
        mode,
        entities,
      } as TransformRequest),
    });

    if (!response.ok) {
      throw new Error(`Transformation failed: ${response.statusText}`);
    }

    return await response.json();
  } catch (error) {
    console.error('Text transformation error:', error);
    return {
      transformed_text: text,
      stats: {
        total_entities: entities.length,
        transformed_count: 0,
        skipped_count: entities.length,
      },
    };
  }
}
