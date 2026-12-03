#[doc = "Register `RX_MEM_INFO` reader"]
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
    #[doc = "Bits 0:12 - Size of RX buffer in 32-bit words."]
    #[inline(always)]
    pub fn rx_buff_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:28 - Number of free 32 bit words in RX buffer."]
    #[inline(always)]
    pub fn rx_free(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x1fff) as u16)
    }
}
#[doc = "`RX_MEM_INFO` register"]
pub struct RX_MEM_INFO_SPEC;
unsafe impl crate::RegisterSpec for RX_MEM_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0080_0080;
}
