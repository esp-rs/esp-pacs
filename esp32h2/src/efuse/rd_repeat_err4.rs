#[doc = "Register `RD_REPEAT_ERR4` reader"]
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
    #[doc = "Bits 0:21 - Indicates a programming error of HYS_EN_PAD1."]
    #[inline(always)]
    pub fn hys_en_pad1_err(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bits 22:23 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved4_err_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:31 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved4_err_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`RD_REPEAT_ERR4` register"]
pub struct RD_REPEAT_ERR4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_ERR4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
