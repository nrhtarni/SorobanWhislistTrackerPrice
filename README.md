# Stellar Wishlist & Price Tracker DApp
Stellar Wishlist & Price Tracker DApp - Blockchain-Based Decentralized Shopping & Price Tracking System

## Project Description
Stellar Wishlist & Price Tracker DApp is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, immutable platform for managing your shopping desires and manually tracking market fluctuations directly on the blockchain. The contract ensures that your data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers.

The system allows users to create, update, and manage their wishlist items, leveraging the efficiency and security of the Stellar network. Each item is uniquely identified and stored within the contract's instance storage, ensuring data persistence and reliability.

## Project Vision
Our vision is to revolutionize personal consumption in the digital age by:

- **Decentralizing Data**: Moving shopping wishlists from centralized trackers to a global, distributed blockchain.
- **Ensuring Ownership**: Empowering users to have complete control and ownership over their digital desires and information.
- **Guaranteeing Immutability**: Providing a permanent, tamper-proof record of items that cannot be altered or deleted by third parties.
- **Enhancing Privacy**: Leveraging blockchain security to protect personal shopping habits from unauthorized access.
- **Building Trustless Systems**: Creating a platform where data integrity is guaranteed by code, not by company promises.

We envision a future where digital information is truly personal and sovereign, empowering individuals with complete autonomy over their digital assets.

## Key Features
### 1. Simple Item Addition
- Add items with just one function call (`add_item`).
- Specify name and target price for each item.
- Automated ID generation for unique identification.
- Persistent storage on the Stellar blockchain.

### 2. Manual Price Tracking
- Update market prices yourself (`update_price`).
- Track fluctuations as you browse different stores.
- Real-time synchronization with the blockchain state.
- Structured data representation for easy frontend integration.

### 3. Secure Removal
- Remove specific items using their unique IDs (`remove_item`).
- Permanent removal from the contract storage.
- Clean and efficient storage management.
- Immediate update of the item list after deletion.

### 4. Transparency and Security
- View all wishlist activities on the blockchain.
- Blockchain-based verification of all storage actions.
- Immutable records of item creation and price updates.
- Protected against unauthorized modifications.

### 5. Stellar Network Integration
- Leverages the high speed and low cost of Stellar.
- Built using the modern Soroban Smart Contract SDK.
- Scalable architecture for growing shopping lists.
- Interoperable with other Stellar-based services.

## Contract Details
- **Contract Address**: `CD4ZFLTJQPQKINGDATUM2WJUCJN6YBZYW5VIJUT3IFR5ANUK7L4JRBOQ`
- **Network**: Stellar Testnet

![Wishlist Preview](screenshot.png)

## Future Scope
### Short-Term Enhancements
- **Category Management**: Add tags and categories to organize wishlist items efficiently.
- **Rich Media Support**: Include image URLs or descriptions for each item.
- **Search Functionality**: Implement advanced search filters for large wishlists.
- **Price Trend Analysis**: Basic logic to compare current vs target price trends.

### Medium-Term Development
- **Collaborative Wishlists**: Implement shared access for families or friends.
- **Permission-based Editing**: Multi-signature requirements for shared shopping lists.
- **Notification System**: Off-chain bridge to alert users when target prices are met.
- **Asset Attachment**: Capability to attach digital assets or tokens to specific items.

### Long-Term Vision
- **Cross-Chain Synchronization**: Extend wishlist storage to multiple blockchain networks.
- **Decentralized UI Hosting**: Host the frontend on IPFS or similar decentralized platforms.
- **AI-Powered Recommendations**: Optional integration with AI to help users find better deals.
- **DAO Governance**: Community-driven protocol improvements and feature prioritization.

### Enterprise Features
- **Inventory Management**: Adapt the system for small business inventory tracking.
- **Immutable Logging**: Create time-locked logs for audit purposes in commercial settings.
- **Automated Reporting**: Automatic inventory triggers for periodic reporting.
- **Multi-Language Support**: Expand accessibility with internationalization.

## Technical Requirements
- Soroban SDK
- Rust programming language
- Stellar blockchain network

## Getting Started
Deploy the smart contract to Stellar's Soroban network and interact with it using the main functions:

- `add_item()` - Create a new wishlist item with a name and target price.
- `update_price()` - Update the current price of an item by its ID.
- `get_items()` - Retrieve all stored items from the contract.
- `remove_item()` - Remove a specific item by its ID.
- `mark_bought()` - Mark an item as purchased.

Stellar Wishlist & Price Tracker DApp - Securing Your Thoughts on the Blockchain
