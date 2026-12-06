import { useState } from 'react';
import { Button, ScrollView, StyleSheet, TextInput } from 'react-native';

import { ThemedText } from '@/components/themed-text';
import { Spacing } from '@/constants/theme';
import { useTheme } from '@/hooks/use-theme';

export default function FormScreen() {
  const theme = useTheme();
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [status, setStatus] = useState('');
  const input = [styles.input, { color: theme.text, borderColor: theme.textSecondary }];
  return (
    <ScrollView
      contentInsetAdjustmentBehavior="automatic"
      style={{ backgroundColor: theme.background }}
      contentContainerStyle={styles.container}>
      <TextInput
        accessibilityLabel="Name"
        placeholder="Name"
        value={name}
        onChangeText={setName}
        style={input}
      />
      <TextInput
        accessibilityLabel="Email"
        placeholder="Email"
        value={email}
        onChangeText={setEmail}
        autoCapitalize="none"
        keyboardType="email-address"
        style={input}
      />
      <Button
        title="Save"
        onPress={() =>
          setStatus(name && email.includes('@') ? 'Saved' : 'Name and a valid email are required')
        }
      />
      {status ? <ThemedText>{status}</ThemedText> : null}
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { padding: Spacing.four, gap: Spacing.three },
  input: { borderWidth: 1, borderRadius: 8, padding: Spacing.three, fontSize: 16 },
});
