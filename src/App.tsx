import { useState } from "react";
import "./App.css";
import MainDiv from "./Components/main/main-div";
import CodeCreation from "./Components/create/code_creation";

function App() {

  const [current_screen, set_current_screen] = useState<number>(0);

  return (
    <main className="container">

      {
        current_screen == 0 ?
          <MainDiv changeScreen={(s: number) => set_current_screen(s)} />
        :
          <CodeCreation changeScreen={(s: number) => set_current_screen(s)} />
      }

    </main>
  );
}

export default App;
