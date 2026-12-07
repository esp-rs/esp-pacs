#[doc = "Register `L1_DBUS2_ACS_NXTLVL_RD_CNT` reader"]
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
    #[doc = "Bits 0:31 - The register records the number of times that L1-DCache accesses L2-Cache due to bus2 accessing L1-DCache."]
    #[inline(always)]
    pub fn l1_dbus2_nxtlvl_rd_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`L1_DBUS2_ACS_NXTLVL_RD_CNT` register"]
pub struct L1_DBUS2_ACS_NXTLVL_RD_CNT_SPEC;
unsafe impl crate::RegisterSpec for L1_DBUS2_ACS_NXTLVL_RD_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
