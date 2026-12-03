#[doc = "Register `RX_MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_MEM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:8 - The number of data in the rx mem"]
    #[inline(always)]
    pub fn rx_mem_fifo_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:16 - I2S rx mem will trigger an interrupt when the data in the mem is over(not including equal) reg_rx_mem_threshold"]
    #[inline(always)]
    pub fn rx_mem_threshold(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 9:16 - I2S rx mem will trigger an interrupt when the data in the mem is over(not including equal) reg_rx_mem_threshold"]
    #[inline(always)]
    pub fn rx_mem_threshold(&mut self) -> crate::FieldWriter<'_, RX_MEM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, RX_MEM_CONF_SPEC, 8>>::new(self, 9)
    }
}
#[doc = "`RX_MEM_CONF` register"]
pub struct RX_MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for RX_MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7e00;
}
