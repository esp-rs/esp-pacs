#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE {
    #[doc = "0: Master mode."]
    Master = 0,
    #[doc = "1: Slave mode."]
    Slave  = 1,
}
impl From<MODE> for bool {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE {
        match self.bits {
            false => MODE::Master,
            true => MODE::Slave,
        }
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MODE::Master
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MODE::Slave
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MODE::Master)
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(MODE::Slave)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tx_fifo_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn rx_fifo_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn rx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tx_slave_mod(&self) -> crate::BitReader<MODE> {
        <crate::BitReader<MODE>>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rx_slave_mod(&self) -> crate::BitReader<MODE> {
        <crate::BitReader<MODE>>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tx_right_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_right_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tx_msb_shift(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn rx_msb_shift(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tx_short_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rx_short_sync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_mono(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tx_msb_right(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rx_msb_right(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sig_loopback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tx_fifo_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn rx_fifo_reset(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tx_slave_mod(&mut self) -> crate::BitWriter<'_, CONF_SPEC, MODE> {
        <crate::BitWriter<'_, CONF_SPEC, MODE>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rx_slave_mod(&mut self) -> crate::BitWriter<'_, CONF_SPEC, MODE> {
        <crate::BitWriter<'_, CONF_SPEC, MODE>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tx_right_first(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_right_first(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tx_msb_shift(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn rx_msb_shift(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tx_short_sync(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rx_short_sync(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tx_mono(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_mono(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tx_msb_right(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rx_msb_right(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sig_loopback(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 18)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_0300;
}
