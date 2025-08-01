use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    system_instruction::create_account,
};

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user_account = next_account_info(iter)?;
    let pda = next_account_info(iter)?;
    let system_program = next_account_info(iter)?;

    let seeds = &[user_account.key.as_ref(), b"client"];
    let (pda_address, bump) = Pubkey::find_program_address(seeds, system_program.key);

    if pda_address.to_string() != pda.key.to_string() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let signer_seeds = &[user_account.key.as_ref(), b"client", &[bump]];

    let ix = create_account(user_account.key, pda.key, 1000000000, 8, program_id);

    invoke_signed(&ix, accounts, &[signer_seeds])?;

    Ok(())
}
