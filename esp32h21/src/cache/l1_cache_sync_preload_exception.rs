#[doc = "Register `L1_CACHE_SYNC_PRELOAD_EXCEPTION` reader"]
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
    #[doc = "Bits 0:1 - The value 2 is Only available which means preload size is error in L1-ICache0."]
    #[inline(always)]
    pub fn l1_icache0_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - The value 2 is Only available which means preload size is error in L1-ICache1."]
    #[inline(always)]
    pub fn l1_icache1_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Represents the error code for the failed preloading operation.\\\\ 2: The preloading size in the L1 cache is wrong\\\\ Other values: reserved\\\\"]
    #[inline(always)]
    pub fn l1_cache_pld_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Represents the error code for the failed synchronization operation.\\\\ 0: Incorrect synchronization map\\\\ 1: Synchronization command conflict\\\\ 2: Incorrect synchronization size\\\\ 3: Reserved\\\\"]
    #[inline(always)]
    pub fn sync_err_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
}
#[doc = "`L1_CACHE_SYNC_PRELOAD_EXCEPTION` register"]
pub struct L1_CACHE_SYNC_PRELOAD_EXCEPTION_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_SYNC_PRELOAD_EXCEPTION_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
