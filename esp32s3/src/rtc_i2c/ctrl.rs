#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1=push pull,0=open drain\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUTPUT_MODE {
    #[doc = "0: Open-drain output."]
    OpenDrain = 0,
    #[doc = "1: Push-pull output."]
    PushPull  = 1,
}
impl From<OUTPUT_MODE> for bool {
    #[inline(always)]
    fn from(variant: OUTPUT_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUTPUT_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUTPUT_MODE {
        match self.bits {
            false => OUTPUT_MODE::OpenDrain,
            true => OUTPUT_MODE::PushPull,
        }
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == OUTPUT_MODE::OpenDrain
    }
    #[doc = "Push-pull output."]
    #[inline(always)]
    pub fn is_push_pull(&self) -> bool {
        *self == OUTPUT_MODE::PushPull
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUTPUT_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(OUTPUT_MODE::OpenDrain)
    }
    #[doc = "Push-pull output."]
    #[inline(always)]
    pub fn push_pull(self) -> &'a mut REG::W {
        self.variant(OUTPUT_MODE::PushPull)
    }
}
#[doc = "1=master,0=slave\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MS_MODE {
    #[doc = "0: Slave mode."]
    Slave  = 0,
    #[doc = "1: Master mode."]
    Master = 1,
}
impl From<MS_MODE> for bool {
    #[inline(always)]
    fn from(variant: MS_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MS_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MS_MODE {
        match self.bits {
            false => MS_MODE::Slave,
            true => MS_MODE::Master,
        }
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MS_MODE::Slave
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MS_MODE::Master
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MS_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Slave)
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Master)
    }
}
#[doc = "transit lsb first\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_ORDER {
    #[doc = "0: MSB first."]
    MsbFirst = 0,
    #[doc = "1: LSB first."]
    LsbFirst = 1,
}
impl From<BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_ORDER {
        match self.bits {
            false => BIT_ORDER::MsbFirst,
            true => BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_ORDER::MsbFirst
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirst)
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirst)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - 1=push pull,0=open drain"]
    #[inline(always)]
    pub fn sda_force_out(&self) -> crate::BitReader<OUTPUT_MODE> {
        <crate::BitReader<OUTPUT_MODE>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1=push pull,0=open drain"]
    #[inline(always)]
    pub fn scl_force_out(&self) -> crate::BitReader<OUTPUT_MODE> {
        <crate::BitReader<OUTPUT_MODE>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1=master,0=slave"]
    #[inline(always)]
    pub fn ms_mode(&self) -> crate::BitReader<MS_MODE> {
        <crate::BitReader<MS_MODE>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - force start"]
    #[inline(always)]
    pub fn trans_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - transit lsb first"]
    #[inline(always)]
    pub fn tx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - receive lsb first"]
    #[inline(always)]
    pub fn rx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 29 - configure i2c ctrl clk enable"]
    #[inline(always)]
    pub fn i2c_ctrl_clk_gate_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - rtc i2c sw reset"]
    #[inline(always)]
    pub fn i2c_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - rtc i2c reg clk gating"]
    #[inline(always)]
    pub fn i2cclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1=push pull,0=open drain"]
    #[inline(always)]
    pub fn sda_force_out(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, OUTPUT_MODE> {
        <crate::BitWriter<'_, CTRL_SPEC, OUTPUT_MODE>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1=push pull,0=open drain"]
    #[inline(always)]
    pub fn scl_force_out(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, OUTPUT_MODE> {
        <crate::BitWriter<'_, CTRL_SPEC, OUTPUT_MODE>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1=master,0=slave"]
    #[inline(always)]
    pub fn ms_mode(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, MS_MODE> {
        <crate::BitWriter<'_, CTRL_SPEC, MS_MODE>>::new(self, 2)
    }
    #[doc = "Bit 3 - force start"]
    #[inline(always)]
    pub fn trans_start(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - transit lsb first"]
    #[inline(always)]
    pub fn tx_lsb_first(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER>>::new(self, 4)
    }
    #[doc = "Bit 5 - receive lsb first"]
    #[inline(always)]
    pub fn rx_lsb_first(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTRL_SPEC, BIT_ORDER>>::new(self, 5)
    }
    #[doc = "Bit 29 - configure i2c ctrl clk enable"]
    #[inline(always)]
    pub fn i2c_ctrl_clk_gate_en(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - rtc i2c sw reset"]
    #[inline(always)]
    pub fn i2c_reset(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - rtc i2c reg clk gating"]
    #[inline(always)]
    pub fn i2cclk_en(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
