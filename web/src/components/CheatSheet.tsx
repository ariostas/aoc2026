import { useMemo, useState } from 'react';
import { Plus, Search } from 'lucide-react';
import { CHEAT_CATEGORIES, CHEAT_SHEET, type CheatItem } from '../data/cheatsheet';

interface CheatSheetProps {
  onInsertSnippet: (snippet: string) => void;
}

export function CheatSheet({ onInsertSnippet }: CheatSheetProps) {
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<CheatItem['category'] | 'All'>('All');

  const items = useMemo(() => {
    const q = query.trim().toLowerCase();
    return CHEAT_SHEET.filter((item) => {
      if (category !== 'All' && item.category !== category) return false;
      if (!q) return true;
      return (
        item.mnemonic.toLowerCase().includes(q) ||
        item.syntax.toLowerCase().includes(q) ||
        item.summary.toLowerCase().includes(q) ||
        item.category.toLowerCase().includes(q)
      );
    });
  }, [query, category]);

  return (
    <div className="panel-body">
      <div className="cheat-filters">
        <div className="search-box">
          <Search size={14} />
          <input
            type="text"
            placeholder="Search instructions (e.g. mulhu, bgeu, carry, lbu)…"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>
        <div className="cheat-cats">
          <button
            className={category === 'All' ? 'active' : ''}
            onClick={() => setCategory('All')}
          >
            All
          </button>
          {CHEAT_CATEGORIES.map((c) => (
            <button
              key={c}
              className={category === c ? 'active' : ''}
              onClick={() => setCategory(c)}
            >
              {c}
            </button>
          ))}
        </div>
      </div>

      <div className="cheat-list">
        {items.map((item) => (
          <div key={item.category + item.mnemonic} className="cheat-card">
            <div className="cheat-card-head">
              <div>
                <span className="cheat-mnemonic">{item.mnemonic}</span>
                <span className="cheat-tag">{item.category}</span>
              </div>
              <button
                className="insert-btn"
                onClick={() => onInsertSnippet(item.snippet)}
                title="Insert snippet at editor cursor"
              >
                <Plus size={12} /> Insert
              </button>
            </div>
            <code className="cheat-syntax">{item.syntax}</code>
            <p className="cheat-summary">{item.summary}</p>
          </div>
        ))}
        {items.length === 0 && <div className="empty-state">No matching instructions.</div>}
      </div>
    </div>
  );
}
