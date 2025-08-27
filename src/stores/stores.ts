import { writable } from 'svelte/store';

export interface Source {
    id: number;
    source: string;
    username: string;
  }

// Stores the id, source, and username
export const sources = writable<Source[]>([]);

// Declares if the modal to add a password is open or not
export const isModalOpen = writable(false);