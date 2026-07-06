
interface CommonInputProps{
    placeholder: string
    value: string
    get_value: Function
}

export default function CommonInput(props: CommonInputProps){
    return(
        <input 
            className="common-input" 
            type="text" 
            placeholder={props.placeholder} 
        
            value={props.value}
            onChange={(t) => props.get_value(t.currentTarget.value)}
        />
    )
}