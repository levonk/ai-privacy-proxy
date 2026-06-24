import { render, screen, fireEvent } from '@testing-library/react';
import { ConfidenceThreshold } from './ConfidenceThreshold';

describe('ConfidenceThreshold', () => {
  const mockOnChange = jest.fn();

  beforeEach(() => {
    mockOnChange.mockClear();
  });

  it('renders with default props', () => {
    render(
      <ConfidenceThreshold
        value={0.7}
        onChange={mockOnChange}
      />
    );

    expect(screen.getByLabelText(/confidence threshold/i)).toBeInTheDocument();
    expect(screen.getByText('70%')).toBeInTheDocument();
  });

  it('displays correct percentage', () => {
    render(
      <ConfidenceThreshold
        value={0.85}
        onChange={mockOnChange}
      />
    );

    expect(screen.getByText('85%')).toBeInTheDocument();
  });

  it('calls onChange when slider is moved', () => {
    render(
      <ConfidenceThreshold
        value={0.5}
        onChange={mockOnChange}
      />
    );

    const slider = screen.getByRole('slider');
    fireEvent.change(slider, { target: { value: '75' } });

    expect(mockOnChange).toHaveBeenCalledWith(0.75);
  });

  it('is disabled when disabled prop is true', () => {
    render(
      <ConfidenceThreshold
        value={0.7}
        onChange={mockOnChange}
        disabled
      />
    );

    const slider = screen.getByRole('slider');
    expect(slider).toBeDisabled();
  });

  it('renders custom label', () => {
    render(
      <ConfidenceThreshold
        value={0.7}
        onChange={mockOnChange}
        label="Custom Label"
      />
    );

    expect(screen.getByText('Custom Label')).toBeInTheDocument();
  });

  it('renders custom description', () => {
    render(
      <ConfidenceThreshold
        value={0.7}
        onChange={mockOnChange}
        description="Custom description"
      />
    );

    expect(screen.getByText('Custom description')).toBeInTheDocument();
  });

  it('respects custom min and max values', () => {
    render(
      <ConfidenceThreshold
        value={0.5}
        onChange={mockOnChange}
        min={0.2}
        max={0.8}
      />
    );

    expect(screen.getByText('20%')).toBeInTheDocument();
    expect(screen.getByText('80%')).toBeInTheDocument();
  });
});
