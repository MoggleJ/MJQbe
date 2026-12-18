import { describe, expect, it } from 'vitest';
import { pickNeighbour, score, type Rect } from './spatial';
import { actionForKey } from './keys';

const r = (left: number, top: number, width = 100, height = 100): Rect => ({ left, top, width, height });

// Grille 3 × 2 de tuiles 100×100 espacées de 20 px.
const grid = [r(0, 0), r(120, 0), r(240, 0), r(0, 120), r(120, 120), r(240, 120)];

describe('pickNeighbour', () => {
  it('se déplace dans une grille', () => {
    expect(pickNeighbour(grid[0], grid, 'right')).toBe(1);
    expect(pickNeighbour(grid[1], grid, 'down')).toBe(4);
    expect(pickNeighbour(grid[4], grid, 'left')).toBe(3);
    expect(pickNeighbour(grid[5], grid, 'up')).toBe(2);
  });

  it('renvoie -1 au bord', () => {
    expect(pickNeighbour(grid[0], grid, 'left')).toBe(-1);
    expect(pickNeighbour(grid[0], grid, 'up')).toBe(-1);
    expect(pickNeighbour(grid[5], grid, 'right')).toBe(-1);
    expect(pickNeighbour(grid[5], grid, 'down')).toBe(-1);
  });

  it("préfère l'élément aligné à un élément plus proche mais décalé", () => {
    const from = r(0, 200);
    const aligned = r(0, 0); // 100 px au-dessus, aligné
    const nearOffset = r(300, 150, 100, 20); // 30 px au-dessus mais 200 px à droite
    expect(pickNeighbour(from, [from, nearOffset, aligned], 'up')).toBe(2);
  });

  it("descend d'une barre large vers la première tuile sous elle", () => {
    const search = r(0, -80, 340, 50);
    const rects = [search, ...grid];
    expect(pickNeighbour(search, rects, 'down')).toBe(1);
  });

  it("monte d'une tuile vers la barre qui la couvre", () => {
    const chips = [r(0, -60, 80, 40), r(90, -60, 80, 40), r(180, -60, 80, 40)];
    expect(pickNeighbour(grid[2], [...chips, ...grid], 'up')).toBe(2);
  });

  it("ignore ce qui est derrière soi", () => {
    expect(score(grid[1], grid[0], 'right')).toBeNull();
    expect(score(grid[4], grid[1], 'down')).toBeNull();
  });

  it("à égalité, garde l'ordre du document", () => {
    const from = r(110, 0, 20, 20);
    const a = r(0, 100, 100, 50);
    const b = r(140, 100, 100, 50);
    expect(pickNeighbour(from, [from, a, b], 'down')).toBe(1);
  });
});

describe('actionForKey', () => {
  const off = { inTextField: false };

  it('traduit les touches de télécommande', () => {
    expect(actionForKey('ArrowUp', off)).toBe('up');
    expect(actionForKey('Enter', off)).toBe('ok');
    expect(actionForKey('Escape', off)).toBe('back');
    expect(actionForKey('Home', off)).toBe('home');
    expect(actionForKey('F1', off)).toBe('home');
    expect(actionForKey('a', off)).toBeNull();
  });

  it('laisse écrire dans un champ de saisie', () => {
    const field = { inTextField: true, caret: { start: 2, end: 2, length: 4 } };
    expect(actionForKey(' ', field)).toBeNull();
    expect(actionForKey('Backspace', field)).toBeNull();
    expect(actionForKey('ArrowLeft', field)).toBeNull();
    expect(actionForKey('ArrowRight', field)).toBeNull();
    expect(actionForKey('ArrowDown', field)).toBe('down');
    expect(actionForKey('Escape', field)).toBe('back');
    expect(actionForKey('F1', field)).toBe('home');
  });

  it('sort du champ quand le curseur est au bord', () => {
    expect(actionForKey('ArrowRight', { inTextField: true, caret: { start: 4, end: 4, length: 4 } })).toBe('right');
    expect(actionForKey('ArrowLeft', { inTextField: true, caret: { start: 0, end: 0, length: 4 } })).toBe('left');
  });
});
