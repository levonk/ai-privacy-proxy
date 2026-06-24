import { render, screen, fireEvent } from '@testing-library/react';
import TextInput from './TextInput';

describe('TextInput', () => {
  it('renders textarea with placeholder', () => {
    render(<TextInput value="" onChange={() => {}} placeholder="Test placeholder" />);
    expect(screen.getByPlaceholderText('Test placeholder')).toBeInTheDocument();
  });

  it('displays character count', () => {
    render(<TextInput value="hello" onChange={() => {}} />);
    expect(screen.getByText('5 characters')).toBeInTheDocument();
  });

  it('displays word count', () => {
    render(<TextInput value="hello world" onChange={() => {}} />);
    expect(screen.getByText('2 words')).toBeInTheDocument();
  });

  it('calls onChange when text is typed', () => {
    const handleChange = jest.fn();
    render(<TextInput value="" onChange={handleChange} />);
    
    const textarea = screen.getByPlaceholderText('Enter text to analyze for PII...');
    fireEvent.change(textarea, { target: { value: 'test' } });
    
    expect(handleChange).toHaveBeenCalledWith('test');
  });
});
