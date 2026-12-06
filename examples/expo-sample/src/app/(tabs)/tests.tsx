import { Link } from 'expo-router';
import { Pressable, ScrollView, StyleSheet, useColorScheme } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

import { ThemedText } from '@/components/themed-text';
import { ThemedView } from '@/components/themed-view';
import { Spacing } from '@/constants/theme';

// Flow F5 edits this line to check Fast Refresh. Do not export it: a route file that exports a
// value other than its component can get a full reload instead of Fast Refresh.
const MARKER = 'Reload marker: A';

const SCREENS = [
  { href: '/form', label: 'Form' },
  { href: '/list', label: 'List' },
  { href: '/keychain', label: 'Keychain' },
  { href: '/location', label: 'Location' },
] as const;

export default function TestsScreen() {
  const scheme = useColorScheme();
  return (
    <ThemedView style={styles.container}>
      <SafeAreaView style={styles.safe}>
        <ScrollView contentContainerStyle={styles.content}>
          <ThemedText type="subtitle">Test screens</ThemedText>
          <ThemedText>{MARKER}</ThemedText>
          <ThemedText>Appearance: {scheme === 'dark' ? 'Dark' : 'Light'}</ThemedText>
          {SCREENS.map((s) => (
            <Link key={s.href} href={s.href} asChild>
              <Pressable accessibilityRole="button" style={styles.row}>
                <ThemedText type="linkPrimary">{s.label}</ThemedText>
              </Pressable>
            </Link>
          ))}
        </ScrollView>
      </SafeAreaView>
    </ThemedView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  safe: { flex: 1 },
  content: { padding: Spacing.four, gap: Spacing.three },
  row: { paddingVertical: Spacing.two },
});
