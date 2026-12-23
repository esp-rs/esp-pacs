#[doc = "Register `CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_MODE {
    #[doc = "0: SPI clock is off when CS becomes inactive."]
    OffWhenInactive = 0,
    #[doc = "1: SPI clock is delayed one cycle after CS becomes inactive."]
    Delay1cycle     = 1,
    #[doc = "2: SPI clock is delayed two cycles after CS becomes inactive."]
    Delay2cycles    = 2,
    #[doc = "3: SPI clock is always on."]
    AlwaysOn        = 3,
}
impl From<CLK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CLK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CLK_MODE {}
impl crate::FieldReader<CLK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_MODE {
        match self.bits {
            0 => CLK_MODE::OffWhenInactive,
            1 => CLK_MODE::Delay1cycle,
            2 => CLK_MODE::Delay2cycles,
            3 => CLK_MODE::AlwaysOn,
            _ => unreachable!(),
        }
    }
    #[doc = "SPI clock is off when CS becomes inactive."]
    #[inline(always)]
    pub fn is_off_when_inactive(&self) -> bool {
        *self == CLK_MODE::OffWhenInactive
    }
    #[doc = "SPI clock is delayed one cycle after CS becomes inactive."]
    #[inline(always)]
    pub fn is_delay1cycle(&self) -> bool {
        *self == CLK_MODE::Delay1cycle
    }
    #[doc = "SPI clock is delayed two cycles after CS becomes inactive."]
    #[inline(always)]
    pub fn is_delay2cycles(&self) -> bool {
        *self == CLK_MODE::Delay2cycles
    }
    #[doc = "SPI clock is always on."]
    #[inline(always)]
    pub fn is_always_on(&self) -> bool {
        *self == CLK_MODE::AlwaysOn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SPI clock is off when CS becomes inactive."]
    #[inline(always)]
    pub fn off_when_inactive(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::OffWhenInactive)
    }
    #[doc = "SPI clock is delayed one cycle after CS becomes inactive."]
    #[inline(always)]
    pub fn delay1cycle(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::Delay1cycle)
    }
    #[doc = "SPI clock is delayed two cycles after CS becomes inactive."]
    #[inline(always)]
    pub fn delay2cycles(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::Delay2cycles)
    }
    #[doc = "SPI clock is always on."]
    #[inline(always)]
    pub fn always_on(self) -> &'a mut REG::W {
        self.variant(CLK_MODE::AlwaysOn)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader<CLK_MODE> {
        <crate::FieldReader<CLK_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - {CPOL, CPHA},1: support spi clk mode 1 and 3, first edge output data B\\[0\\]/B\\[7\\]. 0: support spi clk mode 0 and 2, first edge output data B\\[1\\]/B\\[6\\]."]
    #[inline(always)]
    pub fn clk_mode_13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - It saves half a cycle when tsck is the same as rsck. 1: output data at rsck posedge 0: output data at tsck posedge"]
    #[inline(always)]
    pub fn rsck_data_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1:SPI_BUF16~SPI_BUF17 can be written 0:SPI_BUF16~SPI_BUF17 can not be written. Can be configured in CONF state."]
    #[inline(always)]
    pub fn w16_17_wr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 14:19 - SPI cs signal is delayed by spi clock cycles. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2, CLK_MODE, crate::Safe> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2, CLK_MODE, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - {CPOL, CPHA},1: support spi clk mode 1 and 3, first edge output data B\\[0\\]/B\\[7\\]. 0: support spi clk mode 0 and 2, first edge output data B\\[1\\]/B\\[6\\]."]
    #[inline(always)]
    pub fn clk_mode_13(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - It saves half a cycle when tsck is the same as rsck. 1: output data at rsck posedge 0: output data at tsck posedge"]
    #[inline(always)]
    pub fn rsck_data_out(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1:SPI_BUF16~SPI_BUF17 can be written 0:SPI_BUF16~SPI_BUF17 can not be written. Can be configured in CONF state."]
    #[inline(always)]
    pub fn w16_17_wr_ena(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 14:19 - SPI cs signal is delayed by spi clock cycles. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold_delay(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 6> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 6>>::new(self, 14)
    }
}
#[doc = "`CTRL1` register"]
pub struct CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4010;
}
