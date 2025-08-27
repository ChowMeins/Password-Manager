<script lang='ts'>
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "../../components/Modal.svelte";
  import LockKeyhole from "../../icons/lock-keyhole.svelte";
  import Plus from "../../icons/plus.svelte";
  import Search from "../../icons/search.svelte";
  import { isModalOpen, type Source } from "../../stores/stores";
  import { onMount } from "svelte";
  import { writable } from "svelte/store";
  import { sources } from "../../stores/stores";
  import Logout from "../../icons/logout.svelte";

  let activeSource: Source | null = null;
  let activePassword: String = "";
  async function readDB() {
    try {
      sources.set(await invoke('read_db', {}));
      console.log(sources);
    } catch (e) {
      alert(e);
    }
  }

  async function getPassword() {
    try {
      activePassword = await invoke('show_password', {});
      console.log(activePassword);
    } catch (e) {
      alert(e);
    }
  }
  async function deletePassword(source: string, username: string) {
    try {
      await invoke('delete_password', {source, username});
      sources.set(await invoke('read_db', {}));
      activeSource = null;
    } catch (e) {
      alert(e);
    }
  }

  onMount(async() => {
    await readDB();
    console.log(sources);
  })
</script>

{#if $isModalOpen === true}
<Modal />
{/if}


<div class='w-full h-screen flex roboto'>
  <div class='w-fit h-full bg-[#87c087]'>
    <ul class='h-full flex flex-col'>
      <li class='flex w-full text-center text-white font-bold hover:bg-[#6cb26c] hover:cursor-pointer'> 
        <LockKeyhole className='w-8 h-8 pl-1'/> <p class='w-full my-auto px-2'> Passwords </p>
      </li>
      <button class='flex mt-auto py-2 text-white cursor-pointer hover:bg-[#6cb26c]'> <Logout className='mx-2'/> <p class='mx-auto font-semibold'> Log Out </p> </button>
    </ul>
  </div>
  <div class='w-full flex text-[#0E1B0E] flex flex-col bg-[#E4F1E4]'>
    <form class='w-full flex py-2'>
      <button class='w-fit ml-2 py-2 flex border-2 border-[#6FAE77] rounded-xl cursor-pointer hover:bg-[#F2F8F3]' on:click={() => {isModalOpen.set(true);
        console.log($isModalOpen);
      }}> 
        <Plus className='w-5 h-5 ml-1 my-auto'/>
        <p class='px-2 text-md text-black text-nowrap my-auto'> Add Group </p>
      </button>
      <input type='text' placeholder="Search category" class='w-full h-full flex mx-2 px-2 py-2 bg-white rounded-3xl'>
    </form>
    <main class='w-full h-full flex bg-white'>
      <div class='w-56 shadow-lg'>
        <ul class='flex flex-col'>
          {#each $sources as source}
          <button class='text-left px-2 hover:bg-[#E4F1E7] cursor-pointer' on:click={() => {activeSource = source}}> {source.source} </button>
          {/each}
        </ul>
      </div>
      <div>
        {#if activeSource != null}
          <h1> Source: {activeSource.source}</h1>
          <p> Username: {activeSource.username}</p>

          <button class='bg-green-400 rounded-xl cursor-pointer' on:click={getPassword}> Show Password </button>
          <button class='bg-red-200 rounded-xl cursor-pointer' on:click={() => {
            if (activeSource != null) {
              deletePassword(activeSource.source, activeSource.username);
          }}}> Delete Password </button>
        {/if}
      </div>
    </main>
  </div>
</div>