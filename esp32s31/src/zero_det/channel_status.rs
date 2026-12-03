#[doc = "Register `CHANNEL_STATUS` reader"]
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
    #[doc = "Bit 0 - record the pad comp status for channel 3, 0 means now is neg int , 1 means now is pos int"]
    #[inline(always)]
    pub fn channel_3_pad_comp_status(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - record the pad comp status for channel 2, 0 means now is neg int , 1 means now is pos int"]
    #[inline(always)]
    pub fn channel_2_pad_comp_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - record the pad comp status for channel 1, 0 means now is neg int , 1 means now is pos int"]
    #[inline(always)]
    pub fn channel_1_pad_comp_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "`CHANNEL_STATUS` register"]
pub struct CHANNEL_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CHANNEL_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
