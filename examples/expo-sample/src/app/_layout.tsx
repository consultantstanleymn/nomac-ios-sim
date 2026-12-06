import { DarkTheme, DefaultTheme, Stack, ThemeProvider } from 'expo-router';
import * as SplashScreen from 'expo-splash-screen';
import { useColorScheme } from 'react-native';

import { AnimatedSplashOverlay } from '@/components/animated-icon';

SplashScreen.preventAutoHideAsync();

export default function RootLayout() {
  const colorScheme = useColorScheme();
  return (
    <ThemeProvider value={colorScheme === 'dark' ? DarkTheme : DefaultTheme}>
      <AnimatedSplashOverlay />
      <Stack>
        <Stack.Screen name="(tabs)" options={{ headerShown: false, title: 'Sample' }} />
        <Stack.Screen name="form" options={{ title: 'Form' }} />
        <Stack.Screen name="list" options={{ title: 'List' }} />
        <Stack.Screen name="detail/[id]" options={{ title: 'Detail' }} />
        <Stack.Screen name="keychain" options={{ title: 'Keychain' }} />
        <Stack.Screen name="location" options={{ title: 'Location' }} />
      </Stack>
    </ThemeProvider>
  );
}
