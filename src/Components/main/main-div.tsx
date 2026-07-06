import { useState } from "react";
import CommonButton from "../Button";
import CommonInput from "../Input";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

interface MainDivProps{
    changeScreen: Function
}

export default function MainDiv(props: MainDivProps){

    const [show_div, set_show_div] = useState<number>(0);
    const [driver_running, set_driver_running] = useState<boolean>(false);

    //Create function
    const [url_text, set_url_text] = useState<string>("");

    const [is_running, set_running] = useState<boolean>(false);

    async function open_url(){
        
        const webview = new WebviewWindow("create-automation", {
            url: url_text,
            title: "Criar automação",
        });

        webview.once("tauri://window-created", () => {
            // invoke("execute_bookmarklet", {label: "create-automation", code: `${bookmarklet}`})
        })
        
        props.changeScreen(1)
    }

    async function run_commands(){

        const file = await open({
            multiple: false,
            directory: false
        })

        if(!driver_running){
            invoke("start_driver");
            set_driver_running(true);
        }
        
        invoke("execute_commands", {path: file})
    }
    
    function stop_commands(){
        invoke("stop_commands")
        set_driver_running(false);
        set_running(!is_running)
    }

    return(
        <div style={{alignContent: "center", height: "100%"}}>
            <h1 style={{textAlign: "center"}}>Auto-Flow</h1>
            <div className="main-div-buttons">
                {
                    show_div == 0 ? 
                        <>
                            <CommonButton text="Criar" on_press={() => {set_show_div(1)}}/>
                            <CommonButton text={"Executar"} on_press={() => {run_commands()}} />

                            {
                                driver_running ?
                                    <>
                                        <CommonButton text={"Parar"} on_press={() => {stop_commands()}} />
                                    </>
                                : null
                            }
                        </> 
                    : show_div == 1 ? 
                        <>
                            <div style={{flexDirection: 'row', display: "flex", gap: "8px"}}>
                                <CommonInput placeholder="URL do site" value={url_text} get_value={(t: string) => set_url_text(t)} />
                                <CommonButton text="Ok" on_press={() => {open_url()}}/>
                            </div>
                            <CommonButton text="Voltar" on_press={() => {set_show_div(0)}}/>
                        </>
                    :
                        null
                }
                
            </div>
        </div>
    )
}