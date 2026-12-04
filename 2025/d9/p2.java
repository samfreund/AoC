package d9;

import java.util.LinkedList;
import java.util.HashSet;
import java.util.Set;
import java.util.List;
import java.util.Scanner;
import utils.Pair;
import java.io.File;

class p2 {

	private static Set<Pair<Integer, Integer>> valid = new HashSet<>();
	private static long biggest;

	public static void main(String[] args) throws Exception {
		Scanner in = new Scanner(new File("2025/d9/test.txt"));

		List<Pair<Integer, Integer>> input = new LinkedList<>();

		while (in.hasNextLine()) {
			String[] arr = in.nextLine().split(",");

			input.add(new Pair<Integer, Integer>(Integer.valueOf(arr[0]), Integer.valueOf(arr[1])));
		}

		in.close();
		List<Pair<Integer, Integer>> iter = new LinkedList<>(input);

		// Since it wraps, we link the last to the first
		addToGrid(input.getLast(), input.getFirst());

		while (input.size() > 1) {
			Pair<Integer, Integer> first = input.removeFirst();
			Pair<Integer, Integer> second = input.getFirst();

			addToGrid(first, second);
		}

		while (iter.size() > 1) {
			Pair<Integer, Integer> comp = iter.removeFirst();

			for (Pair<Integer, Integer> p : iter) {
				long size = (long) (Math.abs(comp.x - p.x) + 1) * (long) (Math.abs(comp.y - p.y) + 1);

				if (size < biggest)
					continue;

				if (isValid(comp, p)) {
					biggest = size;
				}
			}
		}
		System.out.println(biggest);

	}

	/**
	 * @param first
	 * @param second
	 * @return
	 */
	private static boolean isValid(Pair<Integer, Integer> first, Pair<Integer, Integer> second) {
		for (int x = Math.min(first.x, second.x) + 1; x < Math.max(first.x, second.x); x++) {
			for (int y = Math.min(first.y, second.y) + 1; y < Math.max(first.y, second.y); y++) {
				if (valid.contains(new Pair<Integer, Integer>(x, y))) {
					continue;
				}

				boolean up = false;
				boolean down = false;
				boolean left = false;
				boolean right = false;

				for (Pair<Integer, Integer> p : valid) {
					if (p.x != x && p.y != y) {
						continue;
					}

					if (p.x == x && !(up && down)) {
						if (p.y > y)
							down = true;
						else
							up = true;
					}

					if (p.y == y && !(left && right)) {
						if (p.x > x)
							right = true;
						else
							left = true;
					}

					if (up && down && left && right)
						break;
				}

				if (!up || !down || !right || !left) {
					return false;
				}
				valid.add(new Pair<Integer, Integer>(x, y));
			}
		}
		return true;
	}

	private static void addToGrid(Pair<Integer, Integer> first, Pair<Integer, Integer> second) {
		valid.add(first);
		valid.add(second);

		if (first.x == second.x) {
			for (int i = Math.min(first.y, second.y) + 1; i < Math.max(first.y, second.y); i++) {
				valid.add(new Pair<Integer, Integer>(first.x, i));
			}
		} else {
			for (int i = Math.min(first.x, second.x) + 1; i < Math.max(first.x, second.x); i++) {
				valid.add(new Pair<Integer, Integer>(i, first.y));
			}
		}
	}

}
