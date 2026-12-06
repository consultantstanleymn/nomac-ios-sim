import * as Location from 'expo-location';
import { useState } from 'react';
import { Button, ScrollView, StyleSheet } from 'react-native';

import { ThemedText } from '@/components/themed-text';
import { Spacing } from '@/constants/theme';
import { useTheme } from '@/hooks/use-theme';

export default function LocationScreen() {
  const theme = useTheme();
  const [auth, setAuth] = useState('unknown');
  const [fix, setFix] = useState('Position: none');

  async function get() {
    try {
      const p = await Location.requestForegroundPermissionsAsync();
      setAuth(p.status);
      if (p.status !== 'granted') return;
      const l = await Location.getCurrentPositionAsync({ accuracy: Location.Accuracy.Balanced });
      setFix(`Lat ${l.coords.latitude.toFixed(4)}, Lon ${l.coords.longitude.toFixed(4)}`);
    } catch (e) {
      setFix(`Location error: ${String(e)}`);
    }
  }

  return (
    <ScrollView
      contentInsetAdjustmentBehavior="automatic"
      style={{ backgroundColor: theme.background }}
      contentContainerStyle={styles.container}>
      <ThemedText>Authorization: {auth}</ThemedText>
      <ThemedText>{fix}</ThemedText>
      <Button title="Get location" onPress={get} />
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { padding: Spacing.four, gap: Spacing.three },
});
