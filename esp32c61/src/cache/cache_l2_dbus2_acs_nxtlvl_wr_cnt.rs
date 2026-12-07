#[doc = "Register `CACHE_L2_DBUS2_ACS_NXTLVL_WR_CNT` reader"]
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
    #[doc = "Bits 0:31 - The register records the number of write back when L1-DCache accesses L2-Cache due to bus2 accessing L1-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus2_nxtlvl_wr_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CACHE_L2_DBUS2_ACS_NXTLVL_WR_CNT` register"]
pub struct CACHE_L2_DBUS2_ACS_NXTLVL_WR_CNT_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_DBUS2_ACS_NXTLVL_WR_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
