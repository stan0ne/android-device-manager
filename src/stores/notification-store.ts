import { create } from "zustand";
import type { NotificationItem } from "@/types/apps";

type NotificationStore = {
  items: NotificationItem[];
  unreadCount: number;
  addNotification: (item: Omit<NotificationItem, "id" | "timestamp" | "read">) => void;
  markAllRead: () => void;
  dismiss: (id: string) => void;
  clearAll: () => void;
};

let nextId: number = 0;

export const useNotificationStore = create<NotificationStore>((set, get) => ({
  items: [],
  unreadCount: 0,
  addNotification: (item) => {
    const notification: NotificationItem = {
      ...item,
      id: `n_${nextId++}`,
      timestamp: Date.now(),
      read: false,
    };
    set((state) => ({
      items: [notification, ...state.items].slice(0, 20),
      unreadCount: state.unreadCount + 1,
    }));
  },
  markAllRead: () => {
    set((state) => ({
      items: state.items.map((n) => ({ ...n, read: true })),
      unreadCount: 0,
    }));
  },
  dismiss: (id) => {
    set((state) => {
      const items = state.items.filter((n) => n.id !== id);
      const unreadCount = items.filter((n) => !n.read).length;
      return { items, unreadCount };
    });
  },
  clearAll: () => set({ items: [], unreadCount: 0 }),
}));
