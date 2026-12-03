#[doc = "Register `CLUT_CNT` reader"]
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
    #[doc = "Bits 0:8 - The write data counter of BLEND0 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend0_clut_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - The write data counter of BLEND1 CLUT in fifo mode."]
    #[inline(always)]
    pub fn blend1_clut_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
}
#[doc = "`CLUT_CNT` register"]
pub struct CLUT_CNT_SPEC;
unsafe impl crate::RegisterSpec for CLUT_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
