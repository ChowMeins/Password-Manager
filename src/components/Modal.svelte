<script lang='ts'>
    import { isModalOpen, sources } from "../stores/stores";
    import Close from "../icons/close.svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { error } from "@sveltejs/kit";

    let source = '';
    let username = '';
    let password = '';

    async function addPassword(source: string, username: string, password: string) {
        try {
            await invoke('add_password', {source, username, password});
            sources.set(await invoke('read_db', {}));
        } catch (error) {
            alert(error);
        }
    }
</script>

<div class="fixed inset-0 bg-black opacity-50"></div> <!-- Dark background -->

<div class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 flex flex-col">
    <div class="w-fit h-fit bg-white shadow-2xl px-6 pt-4 pb-6 rounded-lg">
        <button class='absolute top-0 right-0 -translate-x-1/2 translate-y-1/2 ml-auto cursor-pointer' on:click={() => {isModalOpen.set(false)}}>
            <Close/>
        </button>
        <h1 class="text-xl font-semibold  pb-4">Add Password</h1>
        <form class="w-[252px] flex flex-col space-y-4">
            <label class="flex flex-col"> Source <input type="text" name="source" bind:value={source} class="border p-2 w-full rounded-lg" placeholder='(ex. Google, FaceBook, YouTube)' /> </label>
            <label class="flex flex-col"> Username <input type="text" name="username" bind:value={username} class="border p-2 w-full rounded-lg" placeholder="Enter username here"/> </label>
            <label class="flex flex-col"> Password <input type="password" name="password" bind:value={password} class="border p-2 w-full rounded-lg" placeholder="Enter password here" /> </label>
            <button type="submit" class='w-fit mx-auto p-2 rounded-xl bg-green-400 hover:bg-green-300 cursor-pointer' on:click={() => {
                addPassword(source, username, password); 
                isModalOpen.set(false);
            }}> Submit </button>
        </form>
    </div>
</div>
