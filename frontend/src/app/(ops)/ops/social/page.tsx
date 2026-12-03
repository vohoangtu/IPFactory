import type { Metadata } from 'next';
import { SocialPage } from '@/features/social';

export const metadata: Metadata = { title: 'Xã hội — WorldOS' };

export default function Page() {
  return <SocialPage />;
}
