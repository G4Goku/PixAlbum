import { SHORTCUT_SECTIONS } from "../lib/help";
import { Kbd } from "./Kbd";

/** The keyboard shortcuts, one table for each screen. */
export function HelpShortcuts() {
  return (
    <div className="grid gap-5 sm:grid-cols-2">
      {SHORTCUT_SECTIONS.map((section) => (
        <table key={section.title} className="w-full self-start text-xs">
          <caption className="mb-1.5 text-left font-medium text-mist text-xs">
            {section.title}
          </caption>
          <tbody>
            {section.rows.map((row) => (
              <tr key={row.keys.join(" ")} className="border-line/50 border-t">
                <th scope="row" className="py-1.5 pr-3 text-left font-normal">
                  <span className="flex flex-wrap items-center gap-1">
                    {row.keys.map((k) => (
                      <Kbd key={k} shortcut={k} />
                    ))}
                  </span>
                </th>
                <td className="py-1.5 text-dim">{row.what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ))}
    </div>
  );
}
