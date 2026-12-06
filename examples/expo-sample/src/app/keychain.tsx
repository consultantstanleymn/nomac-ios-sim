import * as SecureStore from 'expo-secure-store';
import { useCallback, useEffect, useState } from 'react';
import { Button, ScrollView, StyleSheet, TextInput } from 'react-native';

import { ThemedText } from '@/components/themed-text';
import { Spacing } from '@/constants/theme';
import { useTheme } from '@/hooks/use-theme';

const KEY = 'sample-secret';

export default function KeychainScreen() {
  const theme = useTheme();
  const [secret, setSecret] = useState('');
  const [status, setStatus] = useState('');
  const [stored, setStored] = useState('Stored: none');

  const load = useCallback(async () => {
    try {
      const v = await SecureStore.getItemAsync(KEY);
      setStored(v ? `Stored: ${v}` : 'Stored: none');
    } catch (e) {
      setStored(`Read error: ${String(e)}`);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <ScrollView
      contentInsetAdjustmentBehavior="automatic"
      style={{ backgroundColor: theme.background }}
      contentContainerStyle={styles.container}>
      <TextInput
        accessibilityLabel="Secret"
        placeholder="Secret"
        value={secret}
        onChangeText={setSecret}
        autoCapitalize="none"
        style={[styles.input, { color: theme.text, borderColor: theme.textSecondary }]}
      />
      <Button
        title="Save secret"
        onPress={async () => {
          try {
            await SecureStore.setItemAsync(KEY, secret);
            setStatus('Keychain: saved');
          } catch (e) {
            setStatus(`Keychain error: ${String(e)}`);
          }
          load();
        }}
      />
      <Button title="Read secret" onPress={load} />
      {status ? <ThemedText>{status}</ThemedText> : null}
      <ThemedText>{stored}</ThemedText>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { padding: Spacing.four, gap: Spacing.three },
  input: { borderWidth: 1, borderRadius: 8, padding: Spacing.three, fontSize: 16 },
});
