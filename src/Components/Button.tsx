
interface CommonButtonProps{
    text: string
    on_press: Function
}

export default function CommonButton(props: CommonButtonProps){
    return(
        <button onClick={() => props.on_press()} className="common-buttons">
            {props.text}
        </button>
    )
}