import { Link } from 'expo-router';
import { FlatList, Pressable, StyleSheet } from 'react-native';

import { ThemedText } from '@/components/themed-text';
import { ThemedView } from '@/components/themed-view';
import { Spacing } from '@/constants/theme';

const ITEMS = Array.from({ length: 60 }, (_, i) => i + 1);

export default function ListScreen() {
  return (
    <ThemedView style={styles.container}>
      <FlatList
        contentInsetAdjustmentBehavior="automatic"
        data={ITEMS}
        keyExtractor={(n) => String(n)}
        renderItem={({ item }) => (
          <Link href={{ pathname: '/detail/[id]', params: { id: String(item) } }} asChild>
            <Pressable accessibilityRole="button" style={styles.row}>
              <ThemedText>Item {item}</ThemedText>
            </Pressable>
          </Link>
        )}
      />
    </ThemedView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  row: { paddingVertical: Spacing.three, paddingHorizontal: Spacing.four },
});
