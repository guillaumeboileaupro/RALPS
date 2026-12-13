import unittest
from models import scaling, boundaries, log_masses, gpu_model, overloaded

class ModelTests(unittest.TestCase):
    def test_scaling(self):
        self.assertAlmostEqual(scaling(16,.5),4)
        self.assertAlmostEqual(scaling(16,1),16)
    def test_geometric_mass(self):
        for p in (4,8,16):
            for m in log_masses(boundaries(1,1000,p,True)):
                self.assertAlmostEqual(m,1/p)
    def test_union(self):
        for b in range(4,17,2):
            edges=sorted(set(boundaries(1,100,b)+boundaries(1,100,b,True)))
            self.assertLessEqual(len(edges)-1,2*b-1)
            self.assertAlmostEqual(sum(log_masses(edges)),1)
    def test_overload(self):
        self.assertEqual(overloaded([50000,80000,70000,480000,170000,60000,50000,40000],8),[3,4])
    def test_gpu(self):
        self.assertAlmostEqual(gpu_model(100_000_000)[0],120)
        self.assertAlmostEqual(gpu_model(100_000_000)[1],73.6)
        self.assertAlmostEqual(gpu_model(100_000_000,resident=True)[1],9.6)

if __name__=="__main__":
    unittest.main()
