import { createRoot } from 'react-dom/client';
import '../styles/base.css';
import './dashboard.css';
import { App } from './App';

createRoot(document.getElementById('root')!).render(<App />);
