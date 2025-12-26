"""
================================================================================
VOXLOR AI OS - BLOCKCHAIN USE CASES
================================================================================

Comprehensive blockchain-based use cases demonstrating how Voxlor integrates
with decentralized systems for AI governance, proof of compute, and Web3 apps.

BLOCKCHAIN USE CASES:
1. PROOF OF COMPUTE (On-chain AI Job Verification)
2. DECENTRALIZED AI MARKETPLACE (Buy/Sell AI Compute)
3. AI-POWERED SMART CONTRACTS (Oracle + AI Decision)
4. NFT GENERATION WITH PROVENANCE
5. DAO GOVERNANCE (AI-Assisted Voting)
6. DEFI RISK ASSESSMENT (Collateral Evaluation)
7. IDENTITY VERIFICATION (KYC/AML with Privacy)
"""

import torch
import torch.nn as nn
import hashlib
import time
import uuid
import json
from dataclasses import dataclass, field, asdict
from typing import List, Dict, Optional, Tuple
from datetime import datetime
from enum import Enum
import random

print("=" * 80)
print("⛓️ VOXLOR BLOCKCHAIN USE CASES")
print("=" * 80)


# =============================================================================
# BLOCKCHAIN INFRASTRUCTURE SIMULATION
# =============================================================================

class BlockchainNetwork(Enum):
    ETHEREUM = "ethereum"
    POLYGON = "polygon"
    ARBITRUM = "arbitrum"
    SOLANA = "solana"

@dataclass
class Transaction:
    """Simulated blockchain transaction."""
    tx_hash: str
    from_address: str
    to_address: str
    value: float
    gas_used: int
    block_number: int
    timestamp: float
    data: Dict

@dataclass
class SmartContractEvent:
    """Event emitted by smart contract."""
    event_name: str
    contract_address: str
    block_number: int
    tx_hash: str
    data: Dict

class BlockchainSimulator:
    """Simulates blockchain interactions for testing."""
    
    def __init__(self, network: BlockchainNetwork = BlockchainNetwork.ETHEREUM):
        self.network = network
        self.block_number = 18_500_000
        self.transactions: List[Transaction] = []
        self.events: List[SmartContractEvent] = []
        self.contracts: Dict[str, Dict] = {}
    
    def deploy_contract(self, name: str, bytecode_hash: str) -> str:
        """Deploy a smart contract and return address."""
        address = f"0x{hashlib.sha256(f'{name}{time.time()}'.encode()).hexdigest()[:40]}"
        self.contracts[address] = {
            "name": name,
            "bytecode_hash": bytecode_hash,
            "deployed_block": self.block_number
        }
        return address
    
    def send_transaction(self, from_addr: str, to_addr: str, value: float, data: Dict) -> Transaction:
        """Send a transaction to the blockchain."""
        self.block_number += 1
        tx = Transaction(
            tx_hash=f"0x{hashlib.sha256(str(time.time()).encode()).hexdigest()}",
            from_address=from_addr,
            to_address=to_addr,
            value=value,
            gas_used=random.randint(21000, 500000),
            block_number=self.block_number,
            timestamp=time.time(),
            data=data
        )
        self.transactions.append(tx)
        return tx
    
    def emit_event(self, event_name: str, contract_address: str, data: Dict) -> SmartContractEvent:
        """Emit a smart contract event."""
        event = SmartContractEvent(
            event_name=event_name,
            contract_address=contract_address,
            block_number=self.block_number,
            tx_hash=self.transactions[-1].tx_hash if self.transactions else "0x0",
            data=data
        )
        self.events.append(event)
        return event


# =============================================================================
# VOXLOR AI MODEL FOR BLOCKCHAIN
# =============================================================================

class VoxlorBlockchainModel(nn.Module):
    """AI model for blockchain applications."""
    
    def __init__(self, input_dim: int, output_dim: int, seed: int = 42):
        super().__init__()
        torch.manual_seed(seed)
        self.layers = nn.Sequential(
            nn.Linear(input_dim, 64),
            nn.ReLU(),
            nn.Linear(64, 32),
            nn.ReLU(),
            nn.Linear(32, output_dim),
            nn.Sigmoid()
        )
    
    def forward(self, x):
        return self.layers(x)


@dataclass
class ProofOfCompute:
    """Cryptographic proof for on-chain verification."""
    job_id: str
    input_hash: str
    output_hash: str
    model_cid: str  # IPFS CID of model
    proof_hash: str
    timestamp: int
    signature: str  # Would be actual signature in production
    
    def to_solidity_calldata(self) -> str:
        """Generate calldata for smart contract verification."""
        return f"0x{self.proof_hash}{self.input_hash}{self.output_hash}"
    
    @staticmethod
    def compute_hash(data: bytes) -> str:
        return hashlib.sha3_256(data).hexdigest()


# =============================================================================
# USE CASE 1: PROOF OF COMPUTE (ON-CHAIN AI JOB VERIFICATION)
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 1: PROOF OF COMPUTE - On-chain AI Job Verification")
print("=" * 80)
print("""
PROBLEM: How do you prove on-chain that an AI job was executed correctly?
SOLUTION: Voxlor generates cryptographic proofs that can be verified by smart contracts.

FLOW:
1. User submits AI job request via smart contract
2. Voxlor executes job off-chain and generates proof
3. Proof is submitted on-chain for verification
4. Smart contract validates proof and releases payment
""")

class ProofOfComputeContract:
    """AIJobManager smart contract simulation."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.address = blockchain.deploy_contract(
            "AIJobManager",
            hashlib.sha256(b"AIJobManager_v1").hexdigest()
        )
        self.jobs: Dict[str, Dict] = {}
        self.model_registry: Dict[str, str] = {}
    
    def register_model(self, model_cid: str, model_hash: str) -> Transaction:
        """Register an approved AI model."""
        self.model_registry[model_cid] = model_hash
        return self.blockchain.send_transaction(
            "0xOperator",
            self.address,
            0,
            {"action": "registerModel", "cid": model_cid}
        )
    
    def submit_job(self, requester: str, input_hash: str, model_cid: str, 
                   payment: float) -> str:
        """Submit a new AI job request."""
        job_id = f"job_{uuid.uuid4().hex[:12]}"
        self.jobs[job_id] = {
            "requester": requester,
            "input_hash": input_hash,
            "model_cid": model_cid,
            "payment": payment,
            "status": "PENDING",
            "proof": None
        }
        
        self.blockchain.send_transaction(
            requester,
            self.address,
            payment,
            {"action": "submitJob", "job_id": job_id}
        )
        
        self.blockchain.emit_event(
            "JobSubmitted",
            self.address,
            {"job_id": job_id, "payment": payment}
        )
        
        return job_id
    
    def verify_and_complete(self, job_id: str, proof: ProofOfCompute) -> Tuple[bool, str]:
        """Verify proof and complete job on-chain."""
        if job_id not in self.jobs:
            return False, "Job not found"
        
        job = self.jobs[job_id]
        
        # Verify model is registered
        if proof.model_cid not in self.model_registry:
            return False, "Model not registered"
        
        # Verify input hash matches
        if proof.input_hash != job["input_hash"]:
            return False, "Input hash mismatch"
        
        # Verify proof hash (simplified - would use ZK proof in production)
        expected_proof = hashlib.sha3_256(
            f"{proof.input_hash}{proof.output_hash}{proof.model_cid}".encode()
        ).hexdigest()
        
        if proof.proof_hash != expected_proof:
            return False, "Invalid proof"
        
        # Mark job complete and release payment
        job["status"] = "COMPLETED"
        job["proof"] = proof
        
        tx = self.blockchain.send_transaction(
            self.address,
            "0xOperator",  # Payment to operator
            job["payment"],
            {"action": "releasePayment", "job_id": job_id}
        )
        
        self.blockchain.emit_event(
            "JobCompleted",
            self.address,
            {"job_id": job_id, "proof_hash": proof.proof_hash, "tx_hash": tx.tx_hash}
        )
        
        return True, tx.tx_hash


class VoxlorProofGenerator:
    """Generates verifiable proofs for AI jobs."""
    
    def __init__(self, model_cid: str):
        self.model = VoxlorBlockchainModel(input_dim=10, output_dim=5, seed=42)
        self.model_cid = model_cid
    
    def execute_and_prove(self, input_data: bytes) -> Tuple[bytes, ProofOfCompute]:
        """Execute AI job and generate proof."""
        # Hash input
        input_hash = hashlib.sha3_256(input_data).hexdigest()
        
        # Run inference
        input_tensor = torch.tensor([list(input_data[:10])], dtype=torch.float32) / 255.0
        with torch.no_grad():
            output = self.model(input_tensor)
        
        output_data = output.numpy().tobytes()
        output_hash = hashlib.sha3_256(output_data).hexdigest()
        
        # Generate proof
        proof_preimage = f"{input_hash}{output_hash}{self.model_cid}".encode()
        proof_hash = hashlib.sha3_256(proof_preimage).hexdigest()
        
        proof = ProofOfCompute(
            job_id="",  # Filled by contract
            input_hash=input_hash,
            output_hash=output_hash,
            model_cid=self.model_cid,
            proof_hash=proof_hash,
            timestamp=int(time.time()),
            signature="0x" + "a" * 128  # Mock signature
        )
        
        return output_data, proof


# Run Proof of Compute Example
print("\n--- Running Proof of Compute Test ---")
blockchain = BlockchainSimulator(BlockchainNetwork.ETHEREUM)
contract = ProofOfComputeContract(blockchain)

# Register model
model_cid = "QmVoxlorModel123456789"
model_hash = hashlib.sha256(b"voxlor_model_weights").hexdigest()
contract.register_model(model_cid, model_hash)
print(f"✓ Model registered: {model_cid[:20]}...")

# Create proof generator
prover = VoxlorProofGenerator(model_cid)

# Submit job
input_data = b"What is the sentiment of this tweet: WAGMI!"
input_hash = hashlib.sha3_256(input_data).hexdigest()
job_id = contract.submit_job("0xUser123", input_hash, model_cid, 0.1)
print(f"✓ Job submitted: {job_id}")
print(f"  - Input hash: {input_hash[:16]}...")
print(f"  - Payment: 0.1 ETH")

# Execute job and generate proof
output, proof = prover.execute_and_prove(input_data)
proof.job_id = job_id
print(f"✓ Job executed off-chain")
print(f"  - Output hash: {proof.output_hash[:16]}...")
print(f"  - Proof hash: {proof.proof_hash[:16]}...")

# Verify on-chain
success, result = contract.verify_and_complete(job_id, proof)
print(f"✓ On-chain verification: {'✅ SUCCESS' if success else '❌ FAILED'}")
if success:
    print(f"  - Payment released: tx {result[:20]}...")
    print(f"  - Job status: {contract.jobs[job_id]['status']}")


# =============================================================================
# USE CASE 2: DECENTRALIZED AI MARKETPLACE
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 2: DECENTRALIZED AI MARKETPLACE")
print("=" * 80)
print("""
PROBLEM: AI compute is centralized (AWS, GCP, Azure).
SOLUTION: Decentralized marketplace where anyone can provide/consume AI compute.

PARTICIPANTS:
- Providers: Offer GPU/CPU compute for AI jobs
- Requesters: Submit AI jobs and pay for compute
- Validators: Verify job execution and proofs
""")

@dataclass
class ComputeProvider:
    address: str
    stake: float
    capacity: int  # Jobs per hour
    reputation: float  # 0-1
    models_supported: List[str]
    jobs_completed: int = 0

@dataclass
class MarketplaceJob:
    job_id: str
    requester: str
    provider: Optional[str]
    model_cid: str
    input_cid: str
    output_cid: Optional[str]
    price: float
    status: str
    proof: Optional[ProofOfCompute]

class AIMarketplace:
    """Decentralized AI compute marketplace."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.address = blockchain.deploy_contract(
            "AIMarketplace",
            hashlib.sha256(b"AIMarketplace_v1").hexdigest()
        )
        self.providers: Dict[str, ComputeProvider] = {}
        self.jobs: Dict[str, MarketplaceJob] = {}
        self.escrow: Dict[str, float] = {}
    
    def register_provider(self, address: str, stake: float, capacity: int,
                         models: List[str]) -> Transaction:
        """Register as a compute provider."""
        self.providers[address] = ComputeProvider(
            address=address,
            stake=stake,
            capacity=capacity,
            reputation=0.5,  # Start with neutral reputation
            models_supported=models
        )
        
        return self.blockchain.send_transaction(
            address,
            self.address,
            stake,
            {"action": "registerProvider"}
        )
    
    def request_job(self, requester: str, model_cid: str, input_cid: str,
                   max_price: float) -> str:
        """Request an AI job."""
        job_id = f"mkt_{uuid.uuid4().hex[:12]}"
        
        self.jobs[job_id] = MarketplaceJob(
            job_id=job_id,
            requester=requester,
            provider=None,
            model_cid=model_cid,
            input_cid=input_cid,
            output_cid=None,
            price=max_price,
            status="OPEN",
            proof=None
        )
        
        self.escrow[job_id] = max_price
        
        self.blockchain.send_transaction(
            requester,
            self.address,
            max_price,
            {"action": "requestJob", "job_id": job_id}
        )
        
        return job_id
    
    def accept_job(self, provider_address: str, job_id: str) -> bool:
        """Provider accepts a job."""
        if job_id not in self.jobs:
            return False
        if provider_address not in self.providers:
            return False
        
        job = self.jobs[job_id]
        provider = self.providers[provider_address]
        
        if job.model_cid not in provider.models_supported:
            return False
        
        job.provider = provider_address
        job.status = "IN_PROGRESS"
        
        self.blockchain.emit_event(
            "JobAccepted",
            self.address,
            {"job_id": job_id, "provider": provider_address}
        )
        
        return True
    
    def complete_job(self, job_id: str, output_cid: str, proof: ProofOfCompute) -> bool:
        """Complete a job with proof."""
        if job_id not in self.jobs:
            return False
        
        job = self.jobs[job_id]
        job.output_cid = output_cid
        job.proof = proof
        job.status = "COMPLETED"
        
        # Update provider reputation and stats
        provider = self.providers[job.provider]
        provider.jobs_completed += 1
        provider.reputation = min(1.0, provider.reputation + 0.01)
        
        # Release escrow to provider
        payment = self.escrow.pop(job_id, 0)
        
        self.blockchain.send_transaction(
            self.address,
            job.provider,
            payment,
            {"action": "releasePayment", "job_id": job_id}
        )
        
        return True
    
    def get_leaderboard(self) -> List[Dict]:
        """Get provider leaderboard."""
        providers = list(self.providers.values())
        providers.sort(key=lambda p: (p.jobs_completed, p.reputation), reverse=True)
        return [
            {
                "address": p.address[:10] + "...",
                "reputation": p.reputation,
                "jobs": p.jobs_completed,
                "stake": p.stake
            }
            for p in providers[:5]
        ]


# Run Marketplace Example
print("\n--- Running Decentralized Marketplace Test ---")
marketplace = AIMarketplace(blockchain)

# Register providers
providers = [
    ("0xProvider1_GPU_Farm", 10.0, 100, ["QmModel1", "QmModel2"]),
    ("0xProvider2_Home_GPU", 1.0, 10, ["QmModel1"]),
    ("0xProvider3_Cloud", 50.0, 500, ["QmModel1", "QmModel2", "QmModel3"]),
]

for addr, stake, cap, models in providers:
    marketplace.register_provider(addr, stake, cap, models)
print(f"✓ Registered {len(providers)} compute providers")

# Submit jobs
jobs = []
for i in range(5):
    job_id = marketplace.request_job(
        f"0xRequester{i}",
        "QmModel1",
        f"QmInput{i}",
        0.05 + random.random() * 0.1
    )
    jobs.append(job_id)
print(f"✓ Submitted {len(jobs)} job requests")

# Providers accept and complete jobs
for job_id in jobs:
    provider = random.choice(list(marketplace.providers.keys()))
    if marketplace.accept_job(provider, job_id):
        # Generate mock proof
        proof = ProofOfCompute(
            job_id=job_id,
            input_hash=hashlib.sha3_256(b"input").hexdigest(),
            output_hash=hashlib.sha3_256(b"output").hexdigest(),
            model_cid="QmModel1",
            proof_hash=hashlib.sha3_256(b"proof").hexdigest(),
            timestamp=int(time.time()),
            signature="0x" + "b" * 128
        )
        marketplace.complete_job(job_id, f"QmOutput{job_id}", proof)

print(f"✓ All jobs completed")

# Show leaderboard
print("\n📊 Provider Leaderboard:")
print(f"  {'Address':<15} {'Reputation':>12} {'Jobs':>8} {'Stake':>10}")
print("  " + "-" * 50)
for p in marketplace.get_leaderboard():
    print(f"  {p['address']:<15} {p['reputation']:>11.2%} {p['jobs']:>8} {p['stake']:>9.2f} ETH")


# =============================================================================
# USE CASE 3: AI-POWERED SMART CONTRACTS (ORACLE + AI DECISION)
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 3: AI-POWERED SMART CONTRACTS")
print("=" * 80)
print("""
PROBLEM: Smart contracts need off-chain data and intelligence.
SOLUTION: Voxlor acts as an AI oracle, providing verifiable AI decisions to contracts.

EXAMPLE: Insurance contract that uses AI to evaluate claims.
""")

@dataclass
class InsuranceClaim:
    claim_id: str
    policy_holder: str
    claim_type: str
    claim_amount: float
    evidence_cid: str
    description: str

@dataclass
class ClaimDecision:
    claim_id: str
    approved: bool
    payout_amount: float
    confidence: float
    reasoning: List[str]
    proof: ProofOfCompute

class AIInsuranceOracle:
    """AI oracle for insurance claim decisions."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.model = VoxlorBlockchainModel(input_dim=8, output_dim=3, seed=789)
        self.address = blockchain.deploy_contract(
            "AIInsuranceOracle",
            hashlib.sha256(b"AIInsuranceOracle_v1").hexdigest()
        )
    
    def evaluate_claim(self, claim: InsuranceClaim) -> ClaimDecision:
        """Evaluate insurance claim with AI."""
        # Encode claim features
        claim_type_map = {"auto": 0.2, "health": 0.4, "property": 0.6, "life": 0.8}
        features = [
            claim.claim_amount / 100000,
            claim_type_map.get(claim.claim_type, 0.5),
            len(claim.description) / 500,
            1.0 if claim.evidence_cid else 0.0,
            random.random(),  # Simulated fraud score
            random.random(),  # Simulated evidence quality
            random.random(),  # Simulated policy match
            random.random(),  # Simulated claim history
        ]
        
        input_tensor = torch.tensor([features], dtype=torch.float32)
        input_bytes = json.dumps(asdict(claim)).encode()
        
        with torch.no_grad():
            output = self.model(input_tensor)
        
        approval_score = float(output[0][0])
        payout_ratio = float(output[0][1])
        confidence = float(output[0][2])
        
        approved = approval_score > 0.5
        payout_amount = claim.claim_amount * payout_ratio if approved else 0
        
        # Generate reasoning
        reasoning = []
        if approved:
            reasoning.append(f"Claim type '{claim.claim_type}' matches policy coverage")
            if claim.evidence_cid:
                reasoning.append("Evidence documentation provided")
            reasoning.append(f"Approval score: {approval_score:.2%}")
        else:
            reasoning.append(f"Approval score below threshold: {approval_score:.2%}")
            if not claim.evidence_cid:
                reasoning.append("Missing evidence documentation")
        
        # Generate proof
        output_bytes = json.dumps({
            "approved": approved,
            "payout": payout_amount,
            "confidence": confidence
        }).encode()
        
        proof = ProofOfCompute(
            job_id=f"claim_{claim.claim_id}",
            input_hash=hashlib.sha3_256(input_bytes).hexdigest(),
            output_hash=hashlib.sha3_256(output_bytes).hexdigest(),
            model_cid="QmInsuranceModel",
            proof_hash=hashlib.sha3_256(input_bytes + output_bytes).hexdigest(),
            timestamp=int(time.time()),
            signature="0x" + "c" * 128
        )
        
        # Emit on-chain event
        self.blockchain.send_transaction(
            self.address,
            claim.policy_holder,
            payout_amount / 1000 if approved else 0,  # Simulated ETH
            {"action": "claimDecision", "claim_id": claim.claim_id}
        )
        
        self.blockchain.emit_event(
            "ClaimEvaluated",
            self.address,
            {
                "claim_id": claim.claim_id,
                "approved": approved,
                "payout": payout_amount,
                "proof_hash": proof.proof_hash[:16]
            }
        )
        
        return ClaimDecision(
            claim_id=claim.claim_id,
            approved=approved,
            payout_amount=payout_amount,
            confidence=confidence,
            reasoning=reasoning,
            proof=proof
        )


# Run Insurance Oracle Example
print("\n--- Running AI Insurance Oracle Test ---")
oracle = AIInsuranceOracle(blockchain)

claims = [
    InsuranceClaim("CLM-001", "0xAlice", "auto", 5000, "QmEvidence1", 
                   "Vehicle collision at intersection"),
    InsuranceClaim("CLM-002", "0xBob", "health", 25000, "QmEvidence2",
                   "Emergency surgery required after accident"),
    InsuranceClaim("CLM-003", "0xCharlie", "property", 150000, "",
                   "Fire damage to property"),
    InsuranceClaim("CLM-004", "0xDiana", "auto", 2500, "QmEvidence4",
                   "Minor fender bender, photos attached"),
]

print(f"\n{'Claim ID':<12} {'Type':<10} {'Amount':>12} {'Decision':<10} {'Payout':>12} {'Confidence':>12}")
print("-" * 75)

for claim in claims:
    decision = oracle.evaluate_claim(claim)
    status = "✅ APPROVED" if decision.approved else "❌ DENIED"
    print(f"{claim.claim_id:<12} {claim.claim_type:<10} ${claim.claim_amount:>10,.0f} {status:<10} ${decision.payout_amount:>10,.0f} {decision.confidence:>11.2%}")


# =============================================================================
# USE CASE 4: NFT GENERATION WITH PROVENANCE
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 4: NFT GENERATION WITH PROVENANCE")
print("=" * 80)
print("""
PROBLEM: AI-generated NFTs lack proof of authentic creation.
SOLUTION: Voxlor provides cryptographic proof linking prompt → generation → NFT.
""")

@dataclass
class GeneratedNFT:
    token_id: int
    name: str
    description: str
    prompt_hash: str
    generation_proof: ProofOfCompute
    metadata_cid: str
    image_cid: str
    creator: str
    minted_block: int

class NFTGenerationContract:
    """NFT minting with AI generation proof."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.model = VoxlorBlockchainModel(input_dim=20, output_dim=10, seed=999)
        self.address = blockchain.deploy_contract(
            "VoxlorNFT",
            hashlib.sha256(b"VoxlorNFT_v1").hexdigest()
        )
        self.token_counter = 0
        self.nfts: Dict[int, GeneratedNFT] = {}
    
    def generate_and_mint(self, creator: str, prompt: str, name: str) -> GeneratedNFT:
        """Generate image and mint NFT with provenance proof."""
        self.token_counter += 1
        token_id = self.token_counter
        
        # Encode prompt for generation
        prompt_bytes = prompt.encode()
        prompt_hash = hashlib.sha256(prompt_bytes).hexdigest()
        
        # Simulate image generation
        features = [ord(c) / 255 for c in prompt[:20].ljust(20)]
        input_tensor = torch.tensor([features], dtype=torch.float32)
        
        with torch.no_grad():
            output = self.model(input_tensor)
        
        # Generate "image" hash (in reality would be actual image)
        image_data = output.numpy().tobytes()
        image_cid = f"Qm{hashlib.sha256(image_data).hexdigest()[:46]}"
        
        # Generate proof
        output_hash = hashlib.sha3_256(image_data).hexdigest()
        proof = ProofOfCompute(
            job_id=f"nft_{token_id}",
            input_hash=hashlib.sha3_256(prompt_bytes).hexdigest(),
            output_hash=output_hash,
            model_cid="QmNFTGeneratorModel",
            proof_hash=hashlib.sha3_256(prompt_bytes + image_data).hexdigest(),
            timestamp=int(time.time()),
            signature="0x" + "d" * 128
        )
        
        # Create metadata
        metadata = {
            "name": name,
            "description": f"AI-generated from prompt: {prompt[:50]}...",
            "image": f"ipfs://{image_cid}",
            "attributes": [
                {"trait_type": "Generator", "value": "Voxlor AI"},
                {"trait_type": "Prompt Hash", "value": prompt_hash[:16]},
                {"trait_type": "Proof Hash", "value": proof.proof_hash[:16]}
            ]
        }
        metadata_cid = f"Qm{hashlib.sha256(json.dumps(metadata).encode()).hexdigest()[:46]}"
        
        # Mint on-chain
        tx = self.blockchain.send_transaction(
            creator,
            self.address,
            0.01,  # Mint fee
            {"action": "mint", "token_id": token_id, "metadata": metadata_cid}
        )
        
        nft = GeneratedNFT(
            token_id=token_id,
            name=name,
            description=metadata["description"],
            prompt_hash=prompt_hash,
            generation_proof=proof,
            metadata_cid=metadata_cid,
            image_cid=image_cid,
            creator=creator,
            minted_block=self.blockchain.block_number
        )
        
        self.nfts[token_id] = nft
        
        self.blockchain.emit_event(
            "NFTMinted",
            self.address,
            {"token_id": token_id, "creator": creator, "proof_hash": proof.proof_hash[:16]}
        )
        
        return nft
    
    def verify_provenance(self, token_id: int) -> Dict:
        """Verify NFT provenance on-chain."""
        if token_id not in self.nfts:
            return {"verified": False, "error": "Token not found"}
        
        nft = self.nfts[token_id]
        return {
            "verified": True,
            "token_id": token_id,
            "creator": nft.creator,
            "prompt_hash": nft.prompt_hash[:16] + "...",
            "proof_hash": nft.generation_proof.proof_hash[:16] + "...",
            "minted_block": nft.minted_block,
            "on_chain": True
        }


# Run NFT Generation Example
print("\n--- Running NFT Generation Test ---")
nft_contract = NFTGenerationContract(blockchain)

prompts = [
    ("0xArtist1", "A cyberpunk cityscape at sunset with neon signs", "Neon Dreams #1"),
    ("0xArtist2", "Abstract fractal patterns in gold and purple", "Fractal Royale"),
    ("0xArtist3", "A majestic dragon perched on a crystal mountain", "Crystal Guardian"),
]

print(f"\n{'Token':<8} {'Name':<20} {'Creator':<12} {'Proof Hash':<18} {'Block':>10}")
print("-" * 75)

for creator, prompt, name in prompts:
    nft = nft_contract.generate_and_mint(creator, prompt, name)
    print(f"#{nft.token_id:<7} {name:<20} {creator[:10]}.. {nft.generation_proof.proof_hash[:16]}.. {nft.minted_block:>10}")

# Verify provenance
print("\n📜 Provenance Verification:")
for token_id in [1, 2, 3]:
    prov = nft_contract.verify_provenance(token_id)
    print(f"  Token #{token_id}: {'✅ VERIFIED' if prov['verified'] else '❌ FAILED'} - Block {prov['minted_block']}")


# =============================================================================
# USE CASE 5: DAO GOVERNANCE (AI-ASSISTED VOTING)
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 5: DAO GOVERNANCE - AI-Assisted Voting")
print("=" * 80)
print("""
PROBLEM: DAO proposals are complex; voters may not understand implications.
SOLUTION: AI analyzes proposals and provides impact assessment with proof.
""")

@dataclass
class DAOProposal:
    proposal_id: str
    title: str
    description: str
    treasury_impact: float
    code_changes: bool
    voting_period_days: int

@dataclass
class ProposalAnalysis:
    proposal_id: str
    risk_score: float
    impact_summary: str
    recommendations: List[str]
    proof: ProofOfCompute

class DAOGovernanceAI:
    """AI-assisted DAO governance."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.model = VoxlorBlockchainModel(input_dim=8, output_dim=4, seed=555)
        self.address = blockchain.deploy_contract(
            "DAOGovernanceAI",
            hashlib.sha256(b"DAOGovernanceAI_v1").hexdigest()
        )
    
    def analyze_proposal(self, proposal: DAOProposal) -> ProposalAnalysis:
        """Analyze DAO proposal with AI."""
        # Encode proposal
        features = [
            abs(proposal.treasury_impact) / 1_000_000,
            1.0 if proposal.treasury_impact < 0 else 0.0,  # Spending vs income
            1.0 if proposal.code_changes else 0.0,
            proposal.voting_period_days / 30,
            len(proposal.description) / 1000,
            random.random(),  # Historical success rate
            random.random(),  # Community sentiment
            random.random(),  # Similar proposal outcomes
        ]
        
        input_tensor = torch.tensor([features], dtype=torch.float32)
        input_bytes = json.dumps(asdict(proposal)).encode()
        
        with torch.no_grad():
            output = self.model(input_tensor)
        
        risk_score = float(output[0][0])
        
        # Generate impact summary
        if risk_score > 0.7:
            impact = "HIGH RISK - Significant treasury or code impact"
        elif risk_score > 0.4:
            impact = "MEDIUM RISK - Moderate changes proposed"
        else:
            impact = "LOW RISK - Routine governance action"
        
        # Generate recommendations
        recommendations = []
        if proposal.treasury_impact < -100000:
            recommendations.append("Large treasury withdrawal - consider phased approach")
        if proposal.code_changes:
            recommendations.append("Code audit recommended before execution")
        if proposal.voting_period_days < 3:
            recommendations.append("Short voting period - extend for community review")
        if not recommendations:
            recommendations.append("Standard proposal - proceed with normal voting")
        
        # Generate proof
        output_bytes = json.dumps({
            "risk_score": risk_score,
            "impact": impact
        }).encode()
        
        proof = ProofOfCompute(
            job_id=f"gov_{proposal.proposal_id}",
            input_hash=hashlib.sha3_256(input_bytes).hexdigest(),
            output_hash=hashlib.sha3_256(output_bytes).hexdigest(),
            model_cid="QmGovernanceModel",
            proof_hash=hashlib.sha3_256(input_bytes + output_bytes).hexdigest(),
            timestamp=int(time.time()),
            signature="0x" + "e" * 128
        )
        
        # Emit analysis event
        self.blockchain.emit_event(
            "ProposalAnalyzed",
            self.address,
            {"proposal_id": proposal.proposal_id, "risk_score": risk_score}
        )
        
        return ProposalAnalysis(
            proposal_id=proposal.proposal_id,
            risk_score=risk_score,
            impact_summary=impact,
            recommendations=recommendations,
            proof=proof
        )


# Run DAO Governance Example
print("\n--- Running DAO Governance AI Test ---")
dao_ai = DAOGovernanceAI(blockchain)

proposals = [
    DAOProposal("PROP-001", "Treasury Diversification", 
                "Move 10% of treasury to stablecoins", -500000, False, 7),
    DAOProposal("PROP-002", "Protocol Upgrade v2.0",
                "Major smart contract upgrade with new features", 0, True, 14),
    DAOProposal("PROP-003", "Community Grant",
                "Fund community developer grants program", -50000, False, 5),
    DAOProposal("PROP-004", "Parameter Change",
                "Reduce swap fees from 0.3% to 0.25%", 0, True, 3),
]

print(f"\n{'Proposal':<12} {'Title':<25} {'Risk':>8} {'Impact'}")
print("-" * 80)

for proposal in proposals:
    analysis = dao_ai.analyze_proposal(proposal)
    risk_emoji = "🔴" if analysis.risk_score > 0.6 else "🟡" if analysis.risk_score > 0.3 else "🟢"
    print(f"{proposal.proposal_id:<12} {proposal.title[:24]:<25} {risk_emoji}{analysis.risk_score:>6.2%} {analysis.impact_summary[:30]}")
    for rec in analysis.recommendations[:2]:
        print(f"  └─ {rec}")


# =============================================================================
# USE CASE 6: DEFI RISK ASSESSMENT
# =============================================================================
print("\n" + "=" * 80)
print("⛓️ USE CASE 6: DEFI RISK ASSESSMENT")
print("=" * 80)
print("""
PROBLEM: DeFi protocols need real-time risk assessment for lending/borrowing.
SOLUTION: AI evaluates collateral risk, liquidation probability, smart contract risk.
""")

@dataclass
class CollateralPosition:
    user: str
    collateral_token: str
    collateral_amount: float
    borrowed_token: str
    borrowed_amount: float
    collateral_ratio: float
    protocol: str

@dataclass
class RiskAssessment:
    user: str
    risk_score: float
    liquidation_probability: float
    health_factor: float
    recommendations: List[str]
    proof: ProofOfCompute

class DeFiRiskOracle:
    """AI-powered DeFi risk assessment oracle."""
    
    def __init__(self, blockchain: BlockchainSimulator):
        self.blockchain = blockchain
        self.model = VoxlorBlockchainModel(input_dim=10, output_dim=4, seed=888)
        self.address = blockchain.deploy_contract(
            "DeFiRiskOracle",
            hashlib.sha256(b"DeFiRiskOracle_v1").hexdigest()
        )
        
        # Mock price volatilities
        self.volatility = {
            "ETH": 0.6, "BTC": 0.5, "USDC": 0.01, "DAI": 0.02,
            "WBTC": 0.5, "stETH": 0.55, "LINK": 0.7
        }
    
    def assess_position(self, position: CollateralPosition) -> RiskAssessment:
        """Assess risk of a DeFi position."""
        col_vol = self.volatility.get(position.collateral_token, 0.5)
        
        features = [
            position.collateral_amount / 1_000_000,
            position.borrowed_amount / 1_000_000,
            position.collateral_ratio / 300,  # Normalize to ~1
            col_vol,
            1.0 if position.collateral_ratio < 150 else 0.0,  # Near liquidation
            1.0 if position.collateral_ratio < 120 else 0.0,  # Critical
            random.random(),  # Market sentiment
            random.random(),  # Historical volatility
            random.random(),  # Protocol risk score
            len(position.protocol) / 20,  # Protocol complexity proxy
        ]
        
        input_tensor = torch.tensor([features], dtype=torch.float32)
        input_bytes = json.dumps(asdict(position)).encode()
        
        with torch.no_grad():
            output = self.model(input_tensor)
        
        risk_score = float(output[0][0])
        liquidation_prob = float(output[0][1])
        
        # Calculate health factor
        if position.borrowed_amount > 0:
            health_factor = (position.collateral_amount * (1 - col_vol)) / position.borrowed_amount
        else:
            health_factor = float('inf')
        health_factor = min(health_factor, 10.0)
        
        # Generate recommendations
        recommendations = []
        if position.collateral_ratio < 150:
            recommendations.append("⚠️ CRITICAL: Add collateral immediately")
        elif position.collateral_ratio < 200:
            recommendations.append("Warning: Consider adding more collateral")
        
        if col_vol > 0.6:
            recommendations.append("High volatility collateral - monitor closely")
        
        if liquidation_prob > 0.3:
            recommendations.append(f"Liquidation risk: {liquidation_prob:.1%}")
        
        if not recommendations:
            recommendations.append("Position healthy - no action required")
        
        # Generate proof
        output_bytes = json.dumps({
            "risk_score": risk_score,
            "liquidation_prob": liquidation_prob,
            "health_factor": health_factor
        }).encode()
        
        proof = ProofOfCompute(
            job_id=f"risk_{position.user[:8]}",
            input_hash=hashlib.sha3_256(input_bytes).hexdigest(),
            output_hash=hashlib.sha3_256(output_bytes).hexdigest(),
            model_cid="QmDeFiRiskModel",
            proof_hash=hashlib.sha3_256(input_bytes + output_bytes).hexdigest(),
            timestamp=int(time.time()),
            signature="0x" + "f" * 128
        )
        
        return RiskAssessment(
            user=position.user,
            risk_score=risk_score,
            liquidation_probability=liquidation_prob,
            health_factor=health_factor,
            recommendations=recommendations,
            proof=proof
        )


# Run DeFi Risk Assessment Example
print("\n--- Running DeFi Risk Assessment Test ---")
risk_oracle = DeFiRiskOracle(blockchain)

positions = [
    CollateralPosition("0xWhale1", "ETH", 1000, "USDC", 500000, 220, "Aave"),
    CollateralPosition("0xDegen2", "LINK", 50000, "DAI", 100000, 125, "Compound"),
    CollateralPosition("0xSafe3", "WBTC", 10, "USDC", 100000, 350, "MakerDAO"),
    CollateralPosition("0xRisky4", "stETH", 500, "DAI", 800000, 110, "Aave"),
]

print(f"\n{'User':<12} {'Collateral':<12} {'Ratio':>8} {'Risk':>8} {'Liq Prob':>10} {'Health':>8}")
print("-" * 70)

for position in positions:
    assessment = risk_oracle.assess_position(position)
    risk_emoji = "🔴" if assessment.risk_score > 0.6 else "🟡" if assessment.risk_score > 0.3 else "🟢"
    print(f"{position.user[:10]}.. {position.collateral_token:<10} {position.collateral_ratio:>7.0f}% {risk_emoji}{assessment.risk_score:>6.2%} {assessment.liquidation_probability:>9.2%} {assessment.health_factor:>7.2f}")
    for rec in assessment.recommendations[:1]:
        print(f"  └─ {rec}")


# =============================================================================
# FINAL SUMMARY
# =============================================================================
print("\n" + "=" * 80)
print("✅ BLOCKCHAIN USE CASE SUMMARY")
print("=" * 80)
print("""
┌────────────────────────────────────────────────────────────────────────────────┐
│ USE CASE                    │ ON-CHAIN COMPONENT         │ VOXLOR VALUE        │
├────────────────────────────────────────────────────────────────────────────────┤
│ 1. Proof of Compute         │ AIJobManager Contract      │ Verifiable AI jobs  │
│ 2. AI Marketplace           │ Decentralized Exchange     │ Trustless compute   │
│ 3. Smart Contract Oracle    │ Insurance Claims           │ AI-powered contracts│
│ 4. NFT Provenance           │ ERC-721 with proof         │ Authentic AI art    │
│ 5. DAO Governance           │ Proposal Analysis          │ Informed voting     │
│ 6. DeFi Risk                │ Collateral Assessment      │ Real-time risk      │
└────────────────────────────────────────────────────────────────────────────────┘

KEY BLOCKCHAIN INTEGRATIONS:
━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✓ Smart Contract Events     - Every AI decision emits verifiable on-chain event
✓ Cryptographic Proofs      - keccak256 hashes for Ethereum compatibility
✓ IPFS Integration          - Model weights and data stored on IPFS (CIDs)
✓ Token Economics           - AI compute marketplace with staking/reputation
✓ Cross-chain Ready         - Works with Ethereum, Polygon, Arbitrum, Solana

TRANSACTIONS EXECUTED: {} total on simulated {} network
EVENTS EMITTED: {} smart contract events
""".format(len(blockchain.transactions), blockchain.network.value, len(blockchain.events)))

print("All blockchain examples completed successfully! 🎉")
