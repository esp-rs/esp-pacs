#[doc = "Register `CH%s_RX_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_RX_CONF1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register marks the ownership of CHANNEL%s's ram block. 1'h1: Receiver is using the ram. 1'h0: APB bus is using the ram.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MEM_OWNER {
    #[doc = "0: APB bus (software) owns the channel RAM block."]
    Sw = 0,
    #[doc = "1: RMT receiver (hardware) owns the channel RAM block."]
    Hw = 1,
}
impl From<MEM_OWNER> for bool {
    #[inline(always)]
    fn from(variant: MEM_OWNER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MEM_OWNER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MEM_OWNER {
        match self.bits {
            false => MEM_OWNER::Sw,
            true => MEM_OWNER::Hw,
        }
    }
    #[doc = "APB bus (software) owns the channel RAM block."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == MEM_OWNER::Sw
    }
    #[doc = "RMT receiver (hardware) owns the channel RAM block."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == MEM_OWNER::Hw
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MEM_OWNER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "APB bus (software) owns the channel RAM block."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut REG::W {
        self.variant(MEM_OWNER::Sw)
    }
    #[doc = "RMT receiver (hardware) owns the channel RAM block."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut REG::W {
        self.variant(MEM_OWNER::Hw)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to enable receiver to receive data on CHANNEL%s."]
    #[inline(always)]
    pub fn rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - This register marks the ownership of CHANNEL%s's ram block. 1'h1: Receiver is using the ram. 1'h0: APB bus is using the ram."]
    #[inline(always)]
    pub fn mem_owner(&self) -> crate::BitReader<MEM_OWNER> {
        <crate::BitReader<MEM_OWNER>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This is the receive filter's enable bit for CHANNEL%s."]
    #[inline(always)]
    pub fn rx_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12 - Ignores the input pulse when its width is smaller than this register value in APB clock periods (in receive mode)."]
    #[inline(always)]
    pub fn rx_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bit 13 - This is the channel %s enable bit for wraparound mode: it will resume receiving at the start when the data to be received is more than its memory size."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable receiver to receive data on CHANNEL%s."]
    #[inline(always)]
    pub fn rx_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset write ram address for CHANNEL%s by accessing receiver."]
    #[inline(always)]
    pub fn mem_wr_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset W/R ram address for CHANNEL%s by accessing apb fifo."]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - This register marks the ownership of CHANNEL%s's ram block. 1'h1: Receiver is using the ram. 1'h0: APB bus is using the ram."]
    #[inline(always)]
    pub fn mem_owner(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC, MEM_OWNER> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC, MEM_OWNER>>::new(self, 3)
    }
    #[doc = "Bit 4 - This is the receive filter's enable bit for CHANNEL%s."]
    #[inline(always)]
    pub fn rx_filter_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:12 - Ignores the input pulse when its width is smaller than this register value in APB clock periods (in receive mode)."]
    #[inline(always)]
    pub fn rx_filter_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, CH_RX_CONF1_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bit 13 - This is the channel %s enable bit for wraparound mode: it will resume receiving at the start when the data to be received is more than its memory size."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn afifo_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - synchronization bit for CHANNEL%s"]
    #[inline(always)]
    pub fn conf_update(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 15)
    }
}
#[doc = "`CH%s_RX_CONF1` register"]
pub struct CH_RX_CONF1_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01e8;
}
