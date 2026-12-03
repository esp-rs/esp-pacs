#[doc = "Register `MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CONF` writer"]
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
    #[doc = "Bit 0 - Set this bit to power down mem.when reg_mem_pd registers in the 3 uarts are all set to 1 mem will enter low power mode."]
    #[inline(always)]
    pub fn mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 3:6 - This register is used to configure the amount of mem allocated to receiver's fifo. the default byte num is 128."]
    #[inline(always)]
    pub fn rx_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:10 - This register is used to configure the amount of mem allocated to transmitter's fifo.the default byte num is 128."]
    #[inline(always)]
    pub fn tx_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
    #[doc = "Bits 15:17 - Refer to the rx_flow_thrhd's description."]
    #[inline(always)]
    pub fn rx_flow_thrhd_h3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - Refer to the rx_tout_thrhd's description."]
    #[inline(always)]
    pub fn rx_tout_thrhd_h3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:22 - Refer to the uart_xon_threshold's description."]
    #[inline(always)]
    pub fn xon_threshold_h2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - Refer to the uart_xoff_threshold's description."]
    #[inline(always)]
    pub fn xoff_threshold_h2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:27 - Refer to the rxfifo_full_thrhd's description."]
    #[inline(always)]
    pub fn rx_mem_full_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Refer to txfifo_empty_thrhd's description."]
    #[inline(always)]
    pub fn tx_mem_empty_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to power down mem.when reg_mem_pd registers in the 3 uarts are all set to 1 mem will enter low power mode."]
    #[inline(always)]
    pub fn mem_pd(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 3:6 - This register is used to configure the amount of mem allocated to receiver's fifo. the default byte num is 128."]
    #[inline(always)]
    pub fn rx_size(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:10 - This register is used to configure the amount of mem allocated to transmitter's fifo.the default byte num is 128."]
    #[inline(always)]
    pub fn tx_size(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 4>>::new(self, 7)
    }
    #[doc = "Bits 15:17 - Refer to the rx_flow_thrhd's description."]
    #[inline(always)]
    pub fn rx_flow_thrhd_h3(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20 - Refer to the rx_tout_thrhd's description."]
    #[inline(always)]
    pub fn rx_tout_thrhd_h3(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:22 - Refer to the uart_xon_threshold's description."]
    #[inline(always)]
    pub fn xon_threshold_h2(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 2>>::new(self, 21)
    }
    #[doc = "Bits 23:24 - Refer to the uart_xoff_threshold's description."]
    #[inline(always)]
    pub fn xoff_threshold_h2(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bits 25:27 - Refer to the rxfifo_full_thrhd's description."]
    #[inline(always)]
    pub fn rx_mem_full_thrhd(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bits 28:30 - Refer to txfifo_empty_thrhd's description."]
    #[inline(always)]
    pub fn tx_mem_empty_thrhd(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 28)
    }
}
#[doc = "`MEM_CONF` register"]
pub struct MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x88;
}
