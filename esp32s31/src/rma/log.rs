#[doc = "Register `LOG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Marks state of rma cert verification result. \\\\ 1: pass\\\\ 0: failed\\\\"]
    #[inline(always)]
    pub fn cert_state(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Marks state of rma public key verification result. \\\\ 1: pass\\\\ 0: failed\\\\"]
    #[inline(always)]
    pub fn public_key_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Marks state of rma sign verification result. \\\\ 1: pass\\\\ 0: failed\\\\"]
    #[inline(always)]
    pub fn sign_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 28 - Marks error nonce config . \\\\ 0 : Use efuse_hash_sg in CERT_REQ or FAST_VEF but key invalid\\\\ 1 : Nonce config pass."]
    #[inline(always)]
    pub fn nonce_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Marks error KM config . \\\\ 0 : Use km but km key invalid\\\\ 1 : KM config pass\\\\"]
    #[inline(always)]
    pub fn km_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Marks error mode config . \\\\ 0 : Invalid mode config\\\\ 1 : MODE config pass\\\\"]
    #[inline(always)]
    pub fn mode_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Marks efuse state . \\\\ 0 : Efuse disable RMA module\\\\ 1 : Efuse pass\\\\"]
    #[inline(always)]
    pub fn efuse_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`LOG` register"]
pub struct LOG_SPEC;
unsafe impl crate::RegisterSpec for LOG_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
