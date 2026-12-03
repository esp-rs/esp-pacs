#[doc = "Register `FIFO_BCNT` reader"]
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
    #[doc = "Bits 0:9 - only for debug"]
    #[inline(always)]
    pub fn out_cmdfifo_outfifo_bcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "`FIFO_BCNT` register"]
pub struct FIFO_BCNT_SPEC;
unsafe impl crate::RegisterSpec for FIFO_BCNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
