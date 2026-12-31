/** How a piece leaves or reloads the page, when the route that draws it says so itself. */
export interface Leaving {
	reload?: () => void;
	land?: (path: string) => void;
}
export const LEAVING = Symbol('leaving');
