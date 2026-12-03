#[doc = "Register `PWR_STATE` reader"]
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
    #[doc = "Bits 13:17 - need_des"]
    #[inline(always)]
    pub fn pmu_backup_st_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn pmu_lp_pwr_st_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bits 23:31 - need_des"]
    #[inline(always)]
    pub fn pmu_hp_pwr_st_state(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 23) & 0x01ff) as u16)
    }
}
#[doc = "`PWR_STATE` register"]
pub struct PWR_STATE_SPEC;
unsafe impl crate::RegisterSpec for PWR_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0080_2000;
}
