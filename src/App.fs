module App

open Fable.Core
open Fable.Core.JsInterop
open Browser.Dom
open Browser.Types

[<Emit("import.meta.env.VITE_WORKER_URL")>]
let getWorkerUrl() : string = jsNative

type WineInput = {
    wine_name: string
    memo: string
    shop_name: string
    wine_type: string
    country: string
    rating: int
    consumed_at: string
    image_data: string
}

let private sendToWorker (input: WineInput) =
    let headers = createObj ["Content-Type" ==> "application/json"]
    let options =
        createObj [
            "method" ==> "POST"
            "headers" ==> headers
            "body" ==> JS.JSON.stringify(input)
        ]
    let workerUrl = getWorkerUrl()
    let fetchPromise : obj = !!window?fetch(workerUrl, options)
    
    let _ : obj =
        fetchPromise?``then``(fun resp ->
            resp?text()?``then``(fun text ->
                console.log("Worker response:", text)
            )
        )


    ()


let sendWineInputJsFromForm () =
    let wineName = (document.getElementById("wine_name") :?> HTMLInputElement).value
    let shopName = (document.getElementById("shop_name") :?> HTMLInputElement).value
    let wineType = (document.getElementById("wine_type") :?> HTMLSelectElement).value
    let country = (document.getElementById("country") :?> HTMLSelectElement).value
    let rating =
        let v = (document.getElementById("rating") :?> HTMLSelectElement).value
        if System.String.IsNullOrWhiteSpace(v) then 0 else int v
    let consumedAt = (document.getElementById("consumed_at") :?> HTMLInputElement).value
    let memo =
        let memoEl = document.getElementById("memo") :?> HTMLInputElement
        memoEl.value
    let imageInput = document.getElementById("image") :?> HTMLInputElement
    let file = if not (isNull imageInput) && imageInput.files.length > 0 then imageInput.files.[0] else null

    let uploadAndSend (imageData: string) =
        let input = {
            wine_name = wineName
            memo = memo
            shop_name = shopName
            wine_type = wineType
            country = country
            rating = rating
            consumed_at = consumedAt
            image_data = imageData
        }
        sendToWorker input

    if not (isNull file) then
        let reader = FileReader.Create()
        reader.onload <- fun _ -> uploadAndSend(reader.result :?> string)
        reader.readAsDataURL(file)
    else
        uploadAndSend ""
    
do window?sendWineInputJsFromForm <- sendWineInputJsFromForm
