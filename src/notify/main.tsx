import { createRoot } from 'react-dom/client';
import '../styles/base.css';
import './notify.css';
import { Notification } from './Notification';

createRoot(document.getElementById('root')!).render(<Notification />);
