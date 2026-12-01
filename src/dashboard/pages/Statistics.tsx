import { useState } from 'react';
import { BarChart } from '../../components/BarChart';
import { Icon, Segmented } from '../../components/ui';
import { formatMl, type Snapshot } from '../../shared/api';

export function Statistics({ snap }: { snap: Snapshot }) {
  const [range, setRange] = useState<7 | 30>(7);
  const [table, setTable] = useState(false);
  const { stats, today } = snap;
  const goal = snap.settings.dailyGoalMl;
  const data = stats.history.slice(-range);
  const rangeTotal = data.reduce((a, d) => a + d.totalMl, 0);
  const goalDays = data.filter((d) => d.totalMl >= goal).length;

  const tiles = [
    { label: 'Today', value: formatMl(today.totalMl), sub: `${today.count} ${today.count === 1 ? 'drink' : 'drinks'}` },
    { label: '7-day average', value: formatMl(stats.avg7Ml), sub: 'per day' },
    { label: '30-day average', value: formatMl(stats.avg30Ml), sub: 'per day' },
    {
      label: 'Streak',
      value: `${stats.streakDays} ${stats.streakDays === 1 ? 'day' : 'days'}`,
      sub: 'daily goal met in a row',
      icon: Icon.flame,
    },
    { label: 'Entries', value: String(stats.totalEntries), sub: `over ${stats.trackedDays} ${stats.trackedDays === 1 ? 'day' : 'days'}` },
    { label: 'Best day', value: formatMl(stats.bestDayMl), sub: 'most in one day' },
  ];

  return (
    <div className="page stats">
      <div className="page-head">
        <div>
          <h1>Statistics</h1>
          <p className="muted">Your hydration at a glance. All data stays on this PC.</p>
        </div>
      </div>

      <div className="tiles">
        {tiles.map((t) => (
          <div className="tile" key={t.label}>
            <div className="tile-label">
              {t.icon}
              {t.label}
            </div>
            <div className="tile-value tabular">{t.value}</div>
            <div className="tile-sub">{t.sub}</div>
          </div>
        ))}
      </div>

      <section className="card">
        <div className="card-head">
          <div>
            <h2>Daily intake</h2>
            <div className="muted small tabular">
              {formatMl(rangeTotal)} in the last {range} days · goal met on {goalDays} of {range}
            </div>
          </div>
          <div className="row-gap">
            <Segmented
              label="Range"
              value={range}
              onChange={setRange}
              options={[
                { value: 7, label: '7 days' },
                { value: 30, label: '30 days' },
              ]}
            />
            <Segmented
              label="View"
              value={table ? 'table' : 'chart'}
              onChange={(v) => setTable(v === 'table')}
              options={[
                { value: 'chart', label: 'Chart' },
                { value: 'table', label: 'Table' },
              ]}
            />
          </div>
        </div>
        {table ? (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Date</th>
                  <th className="num">Total</th>
                  <th className="num">Drinks</th>
                  <th className="num">Of goal</th>
                </tr>
              </thead>
              <tbody>
                {[...data].reverse().map((d) => (
                  <tr key={d.date}>
                    <td>{new Date(d.date + 'T12:00:00').toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' })}</td>
                    <td className="num tabular">{formatMl(d.totalMl)}</td>
                    <td className="num tabular">{d.count}</td>
                    <td className="num tabular">{Math.round((d.totalMl / goal) * 100)}%</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <BarChart data={data} goal={goal} />
        )}
      </section>

      <p className="footnote">
        Your daily target of {formatMl(goal)} is a personal goal you can change in Settings. It is not medical advice;
        how much water is right for you depends on your body, activity and climate.
      </p>
    </div>
  );
}
