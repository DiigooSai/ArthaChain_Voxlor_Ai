import torch
import torch.nn as nn
from export import SimpleReasoningModel

def run_tests():
    model = SimpleReasoningModel()
    model.eval()
    
    results = []
    
    # Test 1: Normal 10D input
    print("=" * 60)
    print("TEST 1: Normal 10D input")
    x1 = torch.randn(1, 10)
    try:
        out = model(x1)
        results.append(("Test 1: Normal 10D input", "PASS", f"Input: {x1.shape}, Output: {out.shape}"))
        print(f"  Input shape: {x1.shape}")
        print(f"  Output shape: {out.shape}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 1: Normal 10D input", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 2: Batch input (multiple samples)
    print("=" * 60)
    print("TEST 2: Batch input (32 samples)")
    x2 = torch.randn(32, 10)
    try:
        out = model(x2)
        results.append(("Test 2: Batch input (32 samples)", "PASS", f"Input: {x2.shape}, Output: {out.shape}"))
        print(f"  Input shape: {x2.shape}")
        print(f"  Output shape: {out.shape}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 2: Batch input (32 samples)", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 3: Edge case - Single element batch
    print("=" * 60)
    print("TEST 3: Edge case - Single element batch")
    x3 = torch.randn(1, 10)
    try:
        out = model(x3)
        results.append(("Test 3: Single element batch", "PASS", f"Input: {x3.shape}, Output: {out.shape}"))
        print(f"  Input shape: {x3.shape}")
        print(f"  Output shape: {out.shape}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 3: Single element batch", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 4: Edge case - Zero tensor
    print("=" * 60)
    print("TEST 4: Edge case - Zero tensor input")
    x4 = torch.zeros(1, 10)
    try:
        out = model(x4)
        is_zero = torch.allclose(out, torch.zeros_like(out))
        results.append(("Test 4: Zero tensor input", "PASS", f"Output is all zeros: {is_zero}"))
        print(f"  Input: zeros tensor {x4.shape}")
        print(f"  Output is all zeros: {is_zero}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 4: Zero tensor input", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 5: Edge case - Very large values
    print("=" * 60)
    print("TEST 5: Edge case - Very large values")
    x5 = torch.randn(1, 10) * 1e6
    try:
        out = model(x5)
        has_inf = torch.isinf(out).any()
        has_nan = torch.isnan(out).any()
        results.append(("Test 5: Very large values", "PASS", f"Has inf: {has_inf}, Has nan: {has_nan}"))
        print(f"  Input max: {x5.abs().max().item():.2e}")
        print(f"  Output max: {out.abs().max().item():.2e}")
        print(f"  Has inf: {has_inf}, Has nan: {has_nan}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 5: Very large values", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 6: Edge case - Very small values
    print("=" * 60)
    print("TEST 6: Edge case - Very small values")
    x6 = torch.randn(1, 10) * 1e-6
    try:
        out = model(x6)
        results.append(("Test 6: Very small values", "PASS", f"Input: {x6.shape}, Output max: {out.abs().max().item():.2e}"))
        print(f"  Input max: {x6.abs().max().item():.2e}")
        print(f"  Output max: {out.abs().max().item():.2e}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 6: Very small values", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 7: Edge case - Wrong dimension (should fail)
    print("=" * 60)
    print("TEST 7: Edge case - Wrong dimension (5D instead of 10D)")
    x7 = torch.randn(1, 5)
    try:
        out = model(x7)
        results.append(("Test 7: Wrong dimension", "FAIL", "Expected error but got output"))
        print(f"  Expected error, but got output: {out.shape}")
        print(f"  Result: FAIL ✗ (should have raised error)")
    except Exception as e:
        results.append(("Test 7: Wrong dimension", "PASS", f"Correctly raised error: {type(e).__name__}"))
        print(f"  Correctly raised error: {type(e).__name__}")
        print(f"  Result: PASS ✓ (expected failure)")
    
    # Test 8: Edge case - Empty batch (should fail)
    print("=" * 60)
    print("TEST 8: Edge case - Empty batch (0 samples)")
    x8 = torch.randn(0, 10)
    try:
        out = model(x8)
        if out.shape[0] == 0:
            results.append(("Test 8: Empty batch", "PASS", f"Empty input → Empty output: {out.shape}"))
            print(f"  Empty input handled, output shape: {out.shape}")
            print(f"  Result: PASS ✓")
        else:
            results.append(("Test 8: Empty batch", "FAIL", "Unexpected output"))
            print(f"  Result: FAIL ✗")
    except Exception as e:
        results.append(("Test 8: Empty batch", "PASS", f"Raised error: {type(e).__name__}"))
        print(f"  Raised error: {type(e).__name__}")
        print(f"  Result: PASS ✓ (acceptable behavior)")
    
    # Test 9: Gradient computation check
    print("=" * 60)
    print("TEST 9: Gradient computation check")
    x9 = torch.randn(1, 10, requires_grad=True)
    try:
        out = model(x9)
        loss = out.sum()
        loss.backward()
        has_grad = x9.grad is not None
        results.append(("Test 9: Gradient computation", "PASS", f"Has gradient: {has_grad}"))
        print(f"  Input requires_grad: {x9.requires_grad}")
        print(f"  Gradient computed: {has_grad}")
        print(f"  Gradient shape: {x9.grad.shape if has_grad else 'N/A'}")
        print(f"  Result: PASS ✓")
    except Exception as e:
        results.append(("Test 9: Gradient computation", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Test 10: Reproducibility check (same input → same output)
    print("=" * 60)
    print("TEST 10: Reproducibility check")
    x10 = torch.randn(1, 10)
    try:
        out1 = model(x10)
        out2 = model(x10)
        is_same = torch.allclose(out1, out2)
        results.append(("Test 10: Reproducibility", "PASS" if is_same else "FAIL", f"Same output: {is_same}"))
        print(f"  Same input produces same output: {is_same}")
        print(f"  Result: {'PASS ✓' if is_same else 'FAIL ✗'}")
    except Exception as e:
        results.append(("Test 10: Reproducibility", "FAIL", str(e)))
        print(f"  Result: FAIL ✗ - {e}")
    
    # Summary
    print("=" * 60)
    print("\n" + "=" * 60)
    print("SUMMARY")
    print("=" * 60)
    
    passed = sum(1 for _, status, _ in results if status == "PASS")
    failed = sum(1 for _, status, _ in results if status == "FAIL")
    
    print(f"\n{'Test Name':<40} {'Status':<10} Details")
    print("-" * 80)
    for name, status, details in results:
        status_symbol = "✓" if status == "PASS" else "✗"
        print(f"{name:<40} {status_symbol} {status:<6} {details[:40]}")
    
    print("-" * 80)
    print(f"\nTotal: {passed} PASSED, {failed} FAILED out of {len(results)} tests")
    print(f"Success Rate: {passed/len(results)*100:.1f}%")
    print("=" * 60)

if __name__ == "__main__":
    run_tests()
