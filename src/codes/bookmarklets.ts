export const bookmarklet: string = `
var selectable = false;
function init() {
    var style = document.getElementsByTagName('style');
    if(style.length == 0){
        style = document.createElement('style');
        style.innerHTML = '*:hover { outline: 2px solid #9eb0e1 !important; } .auto-tooltip { position: fixed; background: #333; color: #fff; padding: 5px 10px; border-radius: 4px; font-size: 12px; z-index: 999999; pointer-events: none; }';
        document.head.appendChild(style);
    }
    else {
        style[style.length-1].innerHTML += '*:hover { outline: 2px solid #9eb0e1 !important; } .auto-tooltip { position: fixed; background: #333; color: #fff; padding: 5px 10px; border-radius: 4px; font-size: 12px; z-index: 999999; pointer-events: none; }'
    }

    var tooltip = document.createElement('div');
    tooltip.className = 'auto-tooltip';
    document.body.appendChild(tooltip);

    var edit_button = document.createElement('button');
    edit_button.id = "auto_flow_btn";
    edit_button.innerText = "Selecionar";
    edit_button.setAttribute('style', 'border: solid; border-bottom-width: 4px; border-color: #849BDB; color: #849BDB; background-color: #2f2f2f; padding: 16px; border-radius: 8px; color: white; font-weight: bold; cursor: pointer; border-width: 2px; position: fixed; top: 0; left: 0; z-index: 99999');
    document.body.appendChild(edit_button);

    document.addEventListener('mousemove', function(e) {
        var el = e.target;
        if(el.id && el.id == "auto_flow_btn"){
            return;
        }

        if(!selectable) return;

        var info = 'Tag: ' + el.tagName.toLowerCase();
        var selector = el.tagName.toLowerCase(); 
        if(el.id){
            info += ' | ID: #' + el.id;
            selector += "#" + el.id;
        } 
        if(el.className && typeof el.className === 'string'){
            info += ' | Class: .' + el.className.split(' ').join('.');
            selector += '.' + el.className.split(' ').join('.');
        }
        
        var elements = Array.from(document.querySelectorAll(selector))
        if(elements.length > 1){
            info += ' | Occurrence: ' + elements.indexOf(el);
        }

        tooltip.innerHTML = info;
        tooltip.style.left = (e.clientX + 15) + 'px';
        tooltip.style.top = (e.clientY + 15) + 'px';
    });

    document.addEventListener('click', function(e) {

        var el = e.target;
        if(el.id && el.id == "auto_flow_btn"){
            selectable = !selectable
            el.innerText = selectable ? "Alterar" : "Selecionar";

            if(selectable) return;
        }

        if(!selectable) return;

        e.preventDefault();
        e.stopPropagation();

        if(el.disabled == "disabled"){
            el.disabled = "enabled"
        }

        var result = "";
        var id = "";
        var tag = "";
        var e_class = "";

        if(el.id){
            id = '#' + el.id;
        }
        
        if(el.className){
            e_class = "." + el.className.split(" ").join(".")
        }
            
        result = el.tagName.toLowerCase() + id + e_class

        var elements = Array.from(document.querySelectorAll(result))
        if(elements.length > 1){
            result += ' ' + elements.indexOf(el);
        }
            
        navigator.clipboard.writeText(result);
        alert("ID Copiado")
    }, true);
}

init()
`