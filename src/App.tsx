import { useState } from "react";
import "./App.css";

type CalculatorState = {
  display: string;
  expression: string;
  result: string;
  justCalculated: boolean;
};

type HistoryItem = {
  expression: string;
  result: string;
};

const buttons = [
  { label: "AC", type: "function" as const, width: 2 },
  { label: "DEL", type: "function" as const },
  { label: "/", type: "operator" as const },
  { label: "7", type: "number" as const },
  { label: "8", type: "number" as const },
  { label: "9", type: "number" as const },
  { label: "*", type: "operator" as const },
  { label: "4", type: "number" as const },
  { label: "5", type: "number" as const },
  { label: "6", type: "number" as const },
  { label: "-", type: "operator" as const },
  { label: "1", type: "number" as const },
  { label: "2", type: "number" as const },
  { label: "3", type: "number" as const },
  { label: "+", type: "operator" as const },
  { label: "0", type: "number" as const, width: 2 },
  { label: ".", type: "number" as const },
  { label: "=", type: "equals" as const },
];

function evaluateExpression(expression: string): string {
  try {
    const result = Function(`"use strict"; return (${expression})`)();
    if (typeof result === 'number' && isFinite(result)) {
      if (Number.isInteger(result) && Math.abs(result) < 1e15) {
        return result.toString();
      }
      return result.toString();
    }
    return "Error";
  } catch {
    return "Error";
  }
}

function App() {
  const [state, setState] = useState<CalculatorState>({
    display: "0",
    expression: "",
    result: "",
    justCalculated: false,
  });
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [showHistory, setShowHistory] = useState(false);

  const handleNumber = (num: string) => {
    setState((prev) => {
      if (prev.justCalculated) {
        return {
          display: num,
          expression: num,
          result: "",
          justCalculated: false,
        };
      }
      const newDisplay = prev.display === "0" ? num : prev.display + num;
      const newExpression = prev.result && !prev.justCalculated 
        ? prev.result + num 
        : prev.expression + num;
      return {
        display: newDisplay,
        expression: newExpression,
        result: prev.result,
        justCalculated: false,
      };
    });
  };

  const handleOperator = (op: string) => {
    setState((prev) => {
      if (prev.justCalculated) {
        return {
          display: op,
          expression: prev.result + op,
          result: "",
          justCalculated: false,
        };
      }
      return {
        display: op,
        expression: prev.expression + op,
        result: prev.result,
        justCalculated: false,
      };
    });
  };

  const handleEquals = async () => {
    if (!state.expression) return;
    let result: string;
    try {
      result = await window.__TAURI__?.core.invoke<string>("calculate_cmd", { 
        expression: state.expression 
      }) ?? evaluateExpression(state.expression);
    } catch {
      result = evaluateExpression(state.expression);
    }
    if (result === "Error" || !result) {
      setState((prev) => ({
        ...prev,
        display: "Error",
        justCalculated: true,
      }));
      return;
    }
    setHistory((prev) => [
      { expression: state.expression, result },
      ...prev.slice(0, 9),
    ]);
    setState({
      display: result,
      expression: result,
      result: result,
      justCalculated: true,
    });
  };

  const handleClear = () => {
    setState((prev) => ({
      ...prev,
      display: "0",
    }));
  };

  const handleAllClear = () => {
    setState({
      display: "0",
      expression: "",
      result: "",
      justCalculated: false,
    });
  };

  const handleBackspace = () => {
    setState((prev) => {
      if (prev.display === "Error") {
        return {
          display: "0",
          expression: "",
          result: "",
          justCalculated: false,
        };
      }
      const newDisplay = prev.display.length > 1 
        ? prev.display.slice(0, -1) 
        : "0";
      const newExpression = prev.expression.length > 1 
        ? prev.expression.slice(0, -1) 
        : "";
      return {
        display: newDisplay,
        expression: newExpression,
        result: prev.result && !prev.justCalculated ? prev.result : "",
        justCalculated: false,
      };
    });
  };

  const handleHistoryClick = (item: HistoryItem) => {
    setState({
      display: item.result,
      expression: item.result,
      result: item.result,
      justCalculated: false,
    });
    setShowHistory(false);
  };

  const getButtonClass = (type: string, width?: number) => {
    const baseClass = "h-14 rounded-xl font-semibold text-lg transition-all duration-150 ";
    let colorClass = "";
    
    switch (type) {
      case "function":
        colorClass = "bg-slate-600 hover:bg-slate-500 text-white";
        break;
      case "operator":
        colorClass = "bg-orange-500 hover:bg-orange-400 text-white";
        break;
      case "equals":
        colorClass = "bg-green-500 hover:bg-green-400 text-white";
        break;
      default:
        colorClass = "bg-slate-700 hover:bg-slate-600 text-white";
    }

    return baseClass + colorClass + (width === 2 ? " col-span-2" : "");
  };

  const handleButtonClick = (btn: typeof buttons[0]) => {
    if (btn.label === "AC") {
      handleAllClear();
    } else if (btn.label === "C") {
      handleClear();
    } else if (btn.label === "DEL") {
      handleBackspace();
    } else if (btn.label === "=") {
      handleEquals();
    } else if (btn.label === "/" || btn.label === "*" || btn.label === "-" || btn.label === "+") {
      handleOperator(btn.label);
    } else {
      handleNumber(btn.label);
    }
  };

  return (
    <div className="min-h-screen bg-[#1a1a2e] p-4 flex items-center justify-center w-full">
      <div className="flex gap-4 justify-center">
        <div className="bg-[#16213e] rounded-2xl p-6 shadow-2xl w-80">
          <div className="flex justify-between items-center mb-4">
            <h1 className="text-white text-xl font-bold">Calculator</h1>
            <button
              onClick={() => setShowHistory(!showHistory)}
              className="text-slate-400 hover:text-white transition-colors"
            >
              <svg xmlns="http://www.w3.org/2000/svg" className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
            </button>
          </div>
          
          <div className="bg-[#0f3460] rounded-xl p-4 mb-4">
            <div className="text-slate-400 text-sm h-6 overflow-hidden text-right">
              {state.expression}
            </div>
            <div className="text-white text-3xl font-bold text-right overflow-hidden">
              {state.display}
            </div>
          </div>

          <div className="grid grid-cols-4 gap-3">
            {buttons.map((btn, index) => (
              <button
                key={index}
                onClick={() => handleButtonClick(btn)}
                className={getButtonClass(btn.type, btn.width)}
              >
                {btn.label}
              </button>
            ))}
          </div>
        </div>

        {showHistory && (
          <div className="bg-[#16213e] rounded-2xl p-6 shadow-2xl w-72">
            <div className="flex justify-between items-center mb-4">
              <h2 className="text-white text-lg font-bold">History</h2>
              <button
                onClick={() => setShowHistory(false)}
                className="text-slate-400 hover:text-white"
              >
                <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
            <div className="space-y-2 max-h-96 overflow-y-auto">
              {history.length === 0 ? (
                <p className="text-slate-400 text-center py-4">No history yet</p>
              ) : (
                history.map((item, index) => (
                  <button
                    key={index}
                    onClick={() => handleHistoryClick(item)}
                    className="w-full text-left p-3 rounded-lg bg-[#0f3460] hover:bg-[#1a4a7a] transition-colors"
                  >
                    <div className="text-slate-400 text-sm truncate">{item.expression}</div>
                    <div className="text-white font-semibold truncate">= {item.result}</div>
                  </button>
                ))
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
