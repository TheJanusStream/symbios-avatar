"""For each sculpted person: every body point's matrix from the sculpt's resting pose to the engine's own (WHO-e.mats). GNM: the gnm/work folder; SCULPTS: where the files go.."""
import sys, os; os.chdir(os.environ['GNM']); sys.path.insert(0,'.'); sys.dont_write_bytecode=True
import numpy as np, forge as F, figure as FG
OUT=os.environ['SCULPTS']+'/'
for sex,n,tall in ((0,'woman',1.70),(1,'man',1.80)):
    raw=open(f'final/{n}.mats','rb').read(); N=int(np.frombuffer(raw,'<u4',1)[0]); rest=np.frombuffer(raw,'<f4',N*3,4+N*48).reshape(N,3).astype(float); skin=np.frombuffer(raw,'<u4',N,4+N*60)
    J=np.array([[float(x) for x in l.split()[1:]] for l in open(f'final/{n}.joints.txt')])
    P,JP,M=FG.pose(rest,J,F.RL,F.ROLL); M=M.copy()
    s=tall/np.ptp(P[skin==1][:,1]); lo=P[skin==1][:,1].min(); M[:,:3]*=s; M[:,1,3]-=lo*s
    E=np.einsum('vab,vb->va',M[:,:3],np.c_[rest,np.ones(N)])
    V,_=F.full(F.V0[sex][0],F.V0[sex][1]); k=tall/np.ptp(V[skin==1][:,1]); V=(V-[0,V[skin==1][:,1].min(),0])*k; M[:,:3,3]+=np.clip(V-E,-.006,.006)*(E[:,1]<1.36*tall/1.7)[:,None]
    open(OUT+n+'-e.mats','wb').write(np.uint32(N).tobytes()+M[:,:3].astype('<f4').tobytes()+rest.astype('<f4').tobytes()+skin.astype('<u4').tobytes())
