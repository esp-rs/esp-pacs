#[doc = "Register `RX_DATA_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_DATA_CFG` writer"]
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
    #[doc = "Bits 9:27 - Configures expected byte number of received data."]
    #[inline(always)]
    pub fn rx_bitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 9) & 0x0007_ffff)
    }
    #[doc = "Bit 28 - Set this bit to invert bit order of one byte sent from RX_FIFO to DMA."]
    #[inline(always)]
    pub fn rx_data_order_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - Configures the rxd bus width. 3'd0: bus width is 1. 3'd1: bus width is 2. 3'd2: bus width is 4. 3'd3: bus width is 8."]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 9:27 - Configures expected byte number of received data."]
    #[inline(always)]
    pub fn rx_bitlen(&mut self) -> crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 19, u32> {
        <crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 19, u32>>::new(self, 9)
    }
    #[doc = "Bit 28 - Set this bit to invert bit order of one byte sent from RX_FIFO to DMA."]
    #[inline(always)]
    pub fn rx_data_order_inv(&mut self) -> crate::BitWriter<'_, RX_DATA_CFG_SPEC> {
        <crate::BitWriter<'_, RX_DATA_CFG_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:31 - Configures the rxd bus width. 3'd0: bus width is 1. 3'd1: bus width is 2. 3'd2: bus width is 4. 3'd3: bus width is 8."]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&mut self) -> crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`RX_DATA_CFG` register"]
pub struct RX_DATA_CFG_SPEC;
unsafe impl crate::RegisterSpec for RX_DATA_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000_0000;
}
