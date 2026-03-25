# Peer-to-Peer-Lending
# Soroban P2P Lending Protocol

## Project Description  
The **Soroban P2P Lending Protocol** is a decentralized, non-custodial lending marketplace built on the Stellar network. It eliminates the need for traditional financial intermediaries by allowing individuals to lend and borrow assets directly through secure, automated smart contracts.

## What it does  
This contract facilitates the entire lifecycle of a simple peer-to-peer loan:
1. **Loan Creation**: A borrower lists a loan request by specifying the desired asset (e.g., USDC), the principal amount, and the total repayment amount (Principal + Interest).
2. **Instant Funding**: A lender can browse open requests and fund them instantly. The contract manages the transfer of assets directly to the borrower.
3. **Trustless Repayment**: The borrower repays the loan through the contract, which ensures the funds reach the original lender's address, closing the ledger entry.

## Features  
* **Atomic Settlements**: Transfers happen atomically—either the loan is fully funded/repaid or the transaction fails, preventing partial-payment errors.
* **Token Agnostic**: Supports any Stellar Asset (SEP-41 compliant), including USDC, XLM, or wrapped BTC.
* **Auth-Strict**: Utilizes Soroban's native `require_auth` to ensure only the legitimate borrower can initiate a repayment and only the lender can initiate funding.
* **Efficient Storage**: Uses `Instance` storage to keep the contract footprint small and transaction costs predictable.

## Deployed Smart Contract Link:
* **Network**: Stellar Testnet  
* **Contract ID**: `CC4LENDING...REPLACE_WITH_YOUR_ACTUAL_ID`  
* **Explorer**: [View on Stellar.expert](https://stellar.expert/explorer/testnet/contract/CATAOWX4MN7LCJBZUZLUZGKSJ7YLTTIQIA4JP3MKDQIJV55K2EIFS7Q3)
