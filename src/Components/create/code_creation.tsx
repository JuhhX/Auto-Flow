import { useEffect, useState } from "react";
import CommonButton from "../Button";
import ArrowLeft from "../icons/arrow_left";
import CommonInput from "../Input";
import Save from "../icons/save";
// import { bookmarklet } from "../main/main-div";
import { invoke } from "@tauri-apps/api/core";
import { bookmarklet } from "../../codes/bookmarklets";
import { save } from "@tauri-apps/plugin-dialog";
import { writeTextFile } from "@tauri-apps/plugin-fs";
import { open } from "@tauri-apps/plugin-dialog";

interface CodeCreationProps{
    changeScreen: Function
}

interface Command{
    key: number
    type: number
    element: string
    value: string
}

export default function CodeCreation(props: CodeCreationProps){

    const [current_command, set_current_command] = useState<number>(0);
    const [current_command_index, set_current_command_index] = useState<number>(0);

    const [instructions, set_instructions] = useState<Command[]>([]);
    const [element_id, set_element_id] = useState<string>("");
    const [instructions_value, set_instructions_value] = useState<string>("");

    function add_command(){

        set_instructions([...instructions, {
            key: Math.random(),
            value: instructions_value,
            element: element_id,
            type: current_command
        }])
        set_current_command_index(current_command_index+1);
        set_element_id("");
        set_instructions_value("");
    }

    function remove_command() {
        set_instructions(i => {
            var new_instructions: Command[] = [];

            for(let count = 0; count < i.length-1; count ++){
                new_instructions.push(i[count])
            }

            return new_instructions;
        })
    }

    async function save_instructions(){
        var lines: string = "";

        instructions.map(i => {
            if(i.type == 0){
                lines += `find(${i.element})\n`
                lines += `click()\n`
            }
            else if(i.type == 1){
                lines += `find(${i.element})\n`
                lines += `write(${i.value})\n`
            }
            else if(i.type == 2){
                lines += `timer(${i.value})\n`
            }
            else if(i.type == 3){
                lines += `site(${i.value})\n`
            }
            else if(i.type == 4){
                lines += `find(${i.element})\n`
                lines += `get_text()\n`
            }
            else if(i.type == 5){
                lines += `loop(${i.value})\n`
            }
            else if(i.type == 6){
                lines += `again()\n`
            }
            else if(i.type == 7){
                lines += `clear()\n`
            }
            else if(i.type == 8){
                lines += `load(${i.value})\n`
            }
            else if(i.type == 9){
                lines += `next_data()\n`
            }
            else if(i.type == 10){
                lines += `previous_data()\n`
            }
        })

        let date: Date = new Date();

        const path = await save({
            title: `Salvar arquivo`,
            defaultPath: `${date.getDate()}-${date.getMonth() + 1}-${date.getFullYear()}-${date.getHours()}-${date.getMinutes()}`,
            filters: [
                {
                    name: `Arquivo de texto`,
                    extensions: ['txt']
                }
            ]
        });

        if(path){
            await writeTextFile(path, lines);
        }
    }

    async function add_bookmarklet(){
        invoke("execute_bookmarklet", {label: "create-automation", code: "window.location.reload()"})
        setTimeout(() => {
            invoke("execute_bookmarklet", {label: "create-automation", code: bookmarklet})
        }, 1500);
    }

    async function load_table(){
        const file = await open({
            multiple: false,
            directory: false
        })

        if(file){
            set_instructions_value(file);
        }
    }

    useEffect(() => {
        set_element_id("");
        set_instructions_value("");
    }, [current_command])

    return (
        <div className="code-creation-div">
            <button className="back-button" onClick={() => props.changeScreen(0)}>
                <ArrowLeft w={32} h={32} color="#9eb0e1" />
            </button>

            <button className="save-button" onClick={() => save_instructions()}>
                <Save w={32} h={32} color="#9eb0e1" />
            </button>

            <div className="code-creation-controller">
                <select value={current_command} onChange={(e) => {set_current_command(Number(e.currentTarget.value))}} className="common-buttons">
                    <option style={{background: "#9eb0e1"}} value={0}>Clicar</option>
                    <option style={{background: "#9eb0e1"}} value={1}>Escrever</option>
                    <option style={{background: "#9eb0e1"}} value={2}>Esperar</option>
                    <option style={{background: "#9eb0e1"}} value={3}>Ir para site</option>
                    <option style={{background: "#9eb0e1"}} value={4}>Pegar texto</option>
                    <option style={{background: "#9eb0e1"}} value={5}>Repetir</option>
                    <option style={{background: "#9eb0e1"}} value={6}>Próxima repetição</option>
                    <option style={{background: "#9eb0e1"}} value={7}>Limpar texto</option>
                    <option style={{background: "#9eb0e1"}} value={8}>Carregar planilha</option>
                    <option style={{background: "#9eb0e1"}} value={9}>Próximo dado</option>
                    <option style={{background: "#9eb0e1"}} value={10}>Dado anterior</option>
                </select>

                {
                    current_command == 0 ?
                        <CommonInput placeholder="ID" value={element_id} get_value={(e: string) => {set_element_id(e)}} />
                    : current_command == 1 ?
                        <>
                            <CommonInput placeholder="Escrever" value={instructions_value} get_value={(e: string) => {set_instructions_value(e)}} />
                            <CommonInput placeholder="ID" value={element_id} get_value={(e: string) => {set_element_id(e)}} />
                        </>
                    : current_command == 2 ?
                        <>
                            <CommonInput placeholder="Tempo" value={instructions_value} get_value={(e: string) => {set_instructions_value(e)}} />
                        </>
                    : current_command == 3 ?
                        <>
                            <CommonInput placeholder="Site" value={instructions_value} get_value={(e: string) => {set_instructions_value(e)}} />
                        </>
                    : current_command == 4 ?
                        <>
                            <CommonInput placeholder="ID" value={element_id} get_value={(e: string) => {set_element_id(e)}} />
                        </>
                    : current_command == 5 ?
                        <>
                            <CommonInput placeholder="Vezes" value={instructions_value} get_value={(e: string) => {set_instructions_value(e)}} />
                        </>
                    : current_command == 6 ?
                        null
                    : current_command == 7 ?
                        <CommonInput placeholder="ID" value={element_id} get_value={(e: string) => {set_element_id(e)}} />
                    : current_command == 8 ?
                        <CommonButton text="Carregar planilha" on_press={() => {load_table()}} />
                    : 
                        null
                }

                <CommonButton text="Adicionar comando" on_press={() => {add_command()}} />
                <CommonButton text={"Editar"} on_press={() => {add_bookmarklet()}} />
                <CommonButton text="Desfazer" on_press={() => {remove_command()}} />
            </div>

            <div style={{width: "50%", userSelect: "text"}}>
                <h1 style={{textAlign: "center"}}>Instruções adicionadas</h1>
                {
                    instructions.map((v, i) => {
                        if(v.type == 0){
                            return <p key={v.key}>{`${i+1}. Clicar em ${v.element}`}</p>
                        }
                        else if(v.type == 1){
                            return <p key={v.key}>{`${i+1}. Escrever ${v.value} em ${v.element}`}</p>
                        }
                        else if(v.type == 2){
                            return <p key={v.key}>{`${i+1}. Esperar ${v.value} segundos`}</p>
                        }
                        else if(v.type == 3){
                            return <p key={v.key}>{`${i+1}. Ir para URL:  ${v.value}`}</p>
                        }
                        else if(v.type == 4){
                            return <p key={v.key}>{`${i+1}. Pegar texto de ${v.element}`}</p>
                        }
                        else if(v.type == 5){
                            return (
                                <>
                                    <p key={v.key}>{`${i+1}. Repetir ${v.value} instruções abaixo: `}</p>
                                    <hr />
                                </>
                            )
                        }
                        else if(v.type == 6){
                            return (
                                <>
                                    <hr />
                                    <p key={v.key}>{`${i+1}. Próxima repetição`}</p>
                                </>
                            )
                        }
                        else if(v.type == 7){
                            return <p key={v.key}>{`${i+1}. Limpar texto de ${v.element}`}</p>
                        }
                        else if(v.type == 8){
                            return <p key={v.key}>{`${i+1}. Carregar planilha em ${v.value}`}</p>
                        }
                        else if(v.type == 9){
                            return <p key={v.key}>{`${i+1}. Próximo dado da planilha`}</p>
                        }
                        return <p key={v.key}>{`${i+1}. Dado anterior da planilha`}</p>
                        
                    })
                }
            </div>
        </div>
    )
}