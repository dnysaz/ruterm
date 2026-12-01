<script lang="ts">
  import Icon from './Icon.svelte';
  import {
    app,
    createVault,
    resetVault,
    setRememberKey,
    unlock,
    unlockWithSavedKey,
  } from '#lib/state.svelte';

  const isSetup = $derived(!app.status?.has_vault);

  let pin = $state('');
  let verify = $state('');
  let localError = $state('');
  let showRecovery = $state(false);
  let resetPin = $state('');
  let resetVerify = $state('');
  let resetToken = $state('');
  let resetError = $state('');

  function digits(value: string, max = 8) {
    return value.replace(/\D/g, '').slice(0, max);
  }

  function validPin(value: string) {
    return /^\d{8}$/.test(value);
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    localError = '';

    if (!validPin(pin)) {
      localError = 'PIN must be exactly 8 digits.';
      return;
    }
    if (isSetup && pin !== verify) {
      localError = 'The PINs do not match.';
      return;
    }

    if (isSetup) await createVault(pin);
    else await unlock(pin);

    pin = '';
    verify = '';
  }

  async function confirmReset() {
    resetError = '';
    if (!validPin(resetPin)) {
      resetError = 'PIN must be exactly 8 digits.';
      return;
    }
    if (resetPin !== resetVerify) {
      resetError = 'The PINs do not match.';
      return;
    }
    if (resetToken !== 'RESET') {
      resetError = 'Type RESET exactly to confirm.';
      return;
    }
    await resetVault(resetPin, resetToken);
    resetPin = '';
    resetVerify = '';
    resetToken = '';
    showRecovery = false;
  }
</script>

<div class="wrap">
  <form class="panel glass" onsubmit={submit}>
    <h1>{isSetup ? 'Create your PIN' : 'Enter your PIN'}</h1>
    <p class="hint">
      {#if isSetup}
        Choose an 8-digit PIN. It derives your encryption key with Argon2id and
        never leaves this device — nobody can recover it for you.
      {:else}
        Enter your 8-digit PIN to decrypt the vault stored on this device.
      {/if}
    </p>

    {#if !isSetup && app.canAutoUnlock}
      <button
        class="btn lg full keychain"
        type="button"
        disabled={app.busy}
        onclick={() => void unlockWithSavedKey()}
      >
        <Icon name="lock" size={15} />
        Unlock with saved key
      </button>
      <div class="or"><span>or enter PIN</span></div>
    {/if}

    <div class="field">
      <label for="pin">PIN</label>
      <input
        id="pin"
        type="password"
        inputmode="numeric"
        pattern="[0-9]*"
        autocomplete={isSetup ? 'new-password' : 'current-password'}
        maxlength="8"
        value={pin}
        placeholder="8 digits"
        oninput={(event) => (pin = digits(event.currentTarget.value))}
      />
    </div>

    {#if isSetup}
      <div class="field">
        <label for="verify">Verify PIN</label>
        <input
          id="verify"
          type="password"
          inputmode="numeric"
          pattern="[0-9]*"
          autocomplete="new-password"
          maxlength="8"
          value={verify}
          placeholder="Repeat 8 digits"
          oninput={(event) => (verify = digits(event.currentTarget.value))}
        />
      </div>
    {/if}

    {#if localError}
      <p class="error">{localError}</p>
    {/if}

    {#if !isSetup}
      <div class="recovery">
        <button class="link" type="button" onclick={() => (showRecovery = !showRecovery)}>
          {showRecovery ? 'Hide recovery options' : "Can't unlock your vault?"}
        </button>
        {#if showRecovery}
          <div class="recovery-box">
            <p class="muted tiny">
              The PIN was never wrong if an older vault asks for a new encryption
              context — reset is the last resort and deletes every host, identity
              and note on this device.
            </p>
            {#if app.canAutoUnlock}
              <button
                class="btn sm full"
                type="button"
                disabled={app.busy}
                onclick={() => void setRememberKey(false)}
              >
                Forget saved key
              </button>
            {/if}
            <div class="field">
              <label for="reset-pin">New PIN</label>
              <input
                id="reset-pin"
                type="password"
                inputmode="numeric"
                maxlength="8"
                value={resetPin}
                placeholder="8 digits"
                oninput={(event) => (resetPin = digits(event.currentTarget.value))}
              />
            </div>
            <div class="field">
              <label for="reset-verify">Verify new PIN</label>
              <input
                id="reset-verify"
                type="password"
                inputmode="numeric"
                maxlength="8"
                value={resetVerify}
                placeholder="Repeat 8 digits"
                oninput={(event) => (resetVerify = digits(event.currentTarget.value))}
              />
            </div>
            <div class="field">
              <label for="reset-token">Type RESET to erase the old vault</label>
              <input
                id="reset-token"
                type="text"
                autocomplete="off"
                bind:value={resetToken}
                placeholder="RESET"
              />
            </div>
            {#if resetError}
              <p class="error">{resetError}</p>
            {/if}
            <button
              class="btn danger sm full"
              type="button"
              disabled={app.busy}
              onclick={() => void confirmReset()}
            >
              Erase data and create a new vault
            </button>
          </div>
        {/if}
      </div>
    {/if}

    <button class="btn primary lg full" type="submit" disabled={app.busy}>
      {#if app.busy}
        Working…
      {:else if isSetup}
        Create PIN
      {:else}
        Unlock
      {/if}
    </button>
  </form>
</div>

<style>
  .wrap {
    height: 100%;
    display: grid;
    place-items: center;
    padding: 62px 32px 32px;
  }
  .panel {
    width: min(430px, 100%);
    padding: 32px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--glass-border);
    background: var(--panel);
  }
  h1 {
    margin: 0 0 8px;
    font-size: 18px;
    font-weight: 600;
  }
  .hint {
    margin: 0 0 22px;
    font-size: 13.5px;
    line-height: 1.65;
    color: var(--text-secondary);
  }
  .full {
    width: 100%;
    margin-top: 4px;
  }
  .error {
    margin: 0 0 12px;
    font-size: 13px;
    color: var(--bad);
  }
  .keychain {
    width: 100%;
    margin-bottom: 4px;
  }
  .or {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 14px 0 16px;
    font-size: 12px;
    color: var(--text-tertiary);
  }
  .or::before,
  .or::after {
    content: '';
    flex: 1;
    height: 1px;
    background: var(--line);
  }
  .recovery {
    margin: 16px 0 4px;
    text-align: center;
  }
  .recovery-box {
    margin-top: 12px;
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--bg-elevated);
    text-align: left;
  }
  .recovery-box p {
    margin: 0 0 12px;
    line-height: 1.6;
  }
  .recovery-box .field {
    margin-bottom: 10px;
  }
  .recovery-box .field label {
    font-size: 12px;
  }
  .recovery-box .field input {
    width: 100%;
    box-sizing: border-box;
  }
  .tiny {
    font-size: 12px;
  }
</style>
