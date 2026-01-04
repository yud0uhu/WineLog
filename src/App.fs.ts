import { Record } from "../fable_modules/fable-library-ts.4.28.0/Types.js";
import { parse, int32 } from "../fable_modules/fable-library-ts.4.28.0/Int32.js";
import { defaultOf, IComparable, IEquatable } from "../fable_modules/fable-library-ts.4.28.0/Util.js";
import { record_type, int32_type, string_type, TypeInfo } from "../fable_modules/fable-library-ts.4.28.0/Reflection.js";
import { some } from "../fable_modules/fable-library-ts.4.28.0/Option.js";
import { isNullOrWhiteSpace } from "../fable_modules/fable-library-ts.4.28.0/String.js";

export class WineInput extends Record implements IEquatable<WineInput>, IComparable<WineInput> {
    readonly wine_name: string;
    readonly memo: string;
    readonly shop_name: string;
    readonly wine_type: string;
    readonly country: string;
    readonly rating: int32;
    readonly consumed_at: string;
    readonly image_data: string;
    constructor(wine_name: string, memo: string, shop_name: string, wine_type: string, country: string, rating: int32, consumed_at: string, image_data: string) {
        super();
        this.wine_name = wine_name;
        this.memo = memo;
        this.shop_name = shop_name;
        this.wine_type = wine_type;
        this.country = country;
        this.rating = (rating | 0);
        this.consumed_at = consumed_at;
        this.image_data = image_data;
    }
}

export function WineInput_$reflection(): TypeInfo {
    return record_type("App.WineInput", [], WineInput, () => [["wine_name", string_type], ["memo", string_type], ["shop_name", string_type], ["wine_type", string_type], ["country", string_type], ["rating", int32_type], ["consumed_at", string_type], ["image_data", string_type]]);
}

function sendToWorker(input: WineInput): void {
    const options: any = {
        method: "POST",
        headers: {
            "Content-Type": "application/json",
        },
        body: JSON.stringify(input),
    };
    const workerUrl: string = import.meta.env.VITE_WORKER_URL;
    const fetchPromise: any = window.fetch(workerUrl, options);
    fetchPromise.then((resp: any): any => ((resp.text()).then((text: any[]): void => {
        console.log(some("Worker response:"), ...text);
    })));
}

export function sendWineInputJsFromForm(): void {
    const wineName: string = (document.getElementById("wine_name") as HTMLInputElement).value;
    const shopName: string = (document.getElementById("shop_name") as HTMLInputElement).value;
    const wineType: string = (document.getElementById("wine_type") as HTMLSelectElement).value;
    const country: string = (document.getElementById("country") as HTMLSelectElement).value;
    let rating: int32;
    const v: string = (document.getElementById("rating") as HTMLSelectElement).value;
    rating = (isNullOrWhiteSpace(v) ? 0 : parse(v, 511, false, 32));
    const consumedAt: string = (document.getElementById("consumed_at") as HTMLInputElement).value;
    let memo: string;
    const memoEl = document.getElementById("memo") as HTMLInputElement;
    memo = memoEl.value;
    const imageInput = document.getElementById("image") as HTMLInputElement;
    const file: File = (!(imageInput == null) && (imageInput.files.length > 0)) ? (imageInput.files[0]) : defaultOf();
    const uploadAndSend = (imageData: string): void => {
        sendToWorker(new WineInput(wineName, memo, shopName, wineType, country, rating, consumedAt, imageData));
    };
    if (!(file == null)) {
        const reader: FileReader = new FileReader();
        reader.onload = ((_arg: Event): void => {
            uploadAndSend(reader.result as string);
        });
        reader.readAsDataURL(file);
    }
    else {
        uploadAndSend("");
    }
}

window.sendWineInputJsFromForm = ((): void => {
    sendWineInputJsFromForm();
});

