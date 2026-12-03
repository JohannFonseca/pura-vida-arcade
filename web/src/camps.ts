// Los campamentos reales del Pura Vida Bootcamp (Oppia Climb), de la base a la cumbre.
export interface Camp {
  name: string;
  tag: string;
  altitude: number;
}

export const CAMPS: Camp[] = [
  { name: "San Gerardo de Rivas", tag: "Base", altitude: 1350 },
  { name: "Llano Bonito", tag: "Campamento 01", altitude: 2500 },
  { name: "Monte Sin Fe", tag: "Campamento 02", altitude: 3000 },
  { name: "Cuesta de los Arrepentidos", tag: "Campamento 03", altitude: 3300 },
  { name: "Base Crestones", tag: "Campamento 04", altitude: 3400 },
  { name: "Valle de los Conejos", tag: "Campamento 05", altitude: 3500 },
  { name: "Cumbre del Chirripó", tag: "Cumbre", altitude: 3821 },
];

export const SUMMIT_BONUS = 100;
export const scoreForCamp = (camp: number) => Math.floor((CAMPS[camp].altitude - CAMPS[0].altitude) / 10);
