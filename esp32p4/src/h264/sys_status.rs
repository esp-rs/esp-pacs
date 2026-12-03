#[doc = "Register `SYS_STATUS` reader"]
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
    #[doc = "Bits 0:8 - Represents current frame number."]
    #[inline(always)]
    pub fn frame_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Represents which register group is used for cur frame.\\\\0: Register group A is used\\\\1: Register group B is used."]
    #[inline(always)]
    pub fn dual_stream_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents the type of current encoding frame.\\\\0: P frame\\\\1: I frame."]
    #[inline(always)]
    pub fn intra_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
#[doc = "`SYS_STATUS` register"]
pub struct SYS_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SYS_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
