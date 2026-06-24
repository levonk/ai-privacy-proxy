export default function Sidebar() {
  return (
    <aside className="w-64 border-r h-screen">
      <nav className="p-4">
        <ul className="space-y-2">
          <li>
            <a href="/" className="block p-2 rounded hover:bg-gray-100">
              Home
            </a>
          </li>
          <li>
            <a href="/configuration" className="block p-2 rounded hover:bg-gray-100">
              Configuration
            </a>
          </li>
          <li>
            <a href="/analytics" className="block p-2 rounded hover:bg-gray-100">
              Analytics
            </a>
          </li>
        </ul>
      </nav>
    </aside>
  );
}
