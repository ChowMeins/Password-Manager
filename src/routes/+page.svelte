<script lang='ts'>
  import { invoke } from "@tauri-apps/api/core";
  import Close from "../icons/close.svelte";
  import { goto } from "$app/navigation";

  let username: string = "";
  let password: string = "";
  let signUpUsername: string = "";
  let signUpPassword: string = "";
  let confirmPassword: string = "";
  let signUpActive: boolean = false;

  function printInfo() {
    console.log(username);
    console.log(password);

  }
  // Create account
  async function createAccount(u: string, p: string, cp: string) {
    if (signUpPassword === confirmPassword) {
      console.log(u, p, cp);
      await invoke("create_account", { username: u, password: p})
        .then((response) => {
          console.log(response);

        })
        .catch((error) => {
          console.log(error);
          alert("An error occurred while creating the account. Please try again.");
        });
      }
    } 
  // Login User
  async function loginUser(u: string, p: string) {
    await invoke("login_account", { username: u, password: p })
      .then(async (response) => {
        if (response === true) {
          await invoke("create_jwt", {username: u}).then((jwt) => {
            sessionStorage.setItem("jwt", jwt as string);
            goto("/home");
        })} else {
          alert("Unable to generate JWT. Please try again.");
        }})
      .catch((error) => {
        console.log(error);
        alert("Invalid login credentials. Please try again.");
      });
  }
</script>

{#if signUpActive == true}
  <div class='w-96 h-fit absolute flex flex-col p-4 z-1 top-1/2 left-1/2 transform: -translate-x-1/2 -translate-y-1/2 rounded-xl bg-white'>
    <button class='cursor-pointer ml-auto' on:click={() => {signUpActive = false}}> <Close /> </button>
    <form class='flex flex-col'>
      <label> Username <input class='w-full p-1 outline-1 outline-stone-400 focus:outline-green-500 rounded-sm' bind:value={signUpUsername} type="text"> </label>
      <label> Password <input class='w-full p-1 outline-1 outline-stone-400 focus:outline-green-500 rounded-sm' bind:value={signUpPassword} type="text"> </label>
      <label> Confirm Password <input class='w-full p-1 outline-1 outline-stone-400 focus:outline-green-500 rounded-sm' bind:value={confirmPassword} type="text"> </label>
    </form>
    <button class='w-fit mx-auto my-4 p-1 rounded-md bg-green-400 cursor-pointer' on:click={() => createAccount(signUpUsername, signUpPassword, confirmPassword)}> Sign Up </button>
  </div>
{/if}
<div class='w-screen h-screen flex bg-green-300 {signUpActive ? 'brightness-50' : ''}'>
  <div class='w-fit h-fit p-4 flex flex-col mx-auto my-auto bg-white rounded-xl'>
    <h1 class='text-center font-bold mb-4'> Personal Password Manager </h1>
    <form class='w-full flex flex-col'>
      <label> Username <input bind:value={username} class='w-full p-1 outline-1 outline-stone-400 focus:outline-green-500 rounded-sm' type="text"></label>
      <label> Password <input bind:value={password} class='w-full p-1 outline-1 outline-stone-400 focus:outline-green-500 rounded-sm' type="text"></label>
    </form>
    <div class='flex flex-col'>
      <button class='p-1 mt-4 mb-4 m-auto bg-green-400 cursor-pointer rounded-md' on:click={() => {loginUser(username, password)}}> Login </button>
      <button class='p-1 m-auto bg-green-400 cursor-pointer rounded-md' on:click={() => {signUpActive = true}}> Sign Up </button>
    </div>
  </div>
</div>