#[doc = "Register `BLOCK_BUF_LEN` reader"]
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
    #[doc = "Bits 0:27 - only for debug"]
    #[inline(always)]
    pub fn out_block_buf_len(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
#[doc = "`BLOCK_BUF_LEN` register"]
pub struct BLOCK_BUF_LEN_SPEC;
unsafe impl crate::RegisterSpec for BLOCK_BUF_LEN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
