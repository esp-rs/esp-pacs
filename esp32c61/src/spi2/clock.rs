#[doc = "Register `CLOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLOCK` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures use standard clock sampling edge or delay the sampling edge by half a cycle in master transfer.\\\\ 0: clock sampling edge is delayed by half a cycle.\\\\ 1: clock sampling edge is standard.\\\\ Can be configured in CONF state.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLK_EDGE_SEL {
    #[doc = "0: Delay sampling edge by half a clock cycle."]
    HalfCycleDelay = 0,
    #[doc = "1: Use standard clock sampling edge."]
    Standard       = 1,
}
impl From<CLK_EDGE_SEL> for bool {
    #[inline(always)]
    fn from(variant: CLK_EDGE_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CLK_EDGE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_EDGE_SEL {
        match self.bits {
            false => CLK_EDGE_SEL::HalfCycleDelay,
            true => CLK_EDGE_SEL::Standard,
        }
    }
    #[doc = "Delay sampling edge by half a clock cycle."]
    #[inline(always)]
    pub fn is_half_cycle_delay(&self) -> bool {
        *self == CLK_EDGE_SEL::HalfCycleDelay
    }
    #[doc = "Use standard clock sampling edge."]
    #[inline(always)]
    pub fn is_standard(&self) -> bool {
        *self == CLK_EDGE_SEL::Standard
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CLK_EDGE_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Delay sampling edge by half a clock cycle."]
    #[inline(always)]
    pub fn half_cycle_delay(self) -> &'a mut REG::W {
        self.variant(CLK_EDGE_SEL::HalfCycleDelay)
    }
    #[doc = "Use standard clock sampling edge."]
    #[inline(always)]
    pub fn standard(self) -> &'a mut REG::W {
        self.variant(CLK_EDGE_SEL::Standard)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - In master transfer, this field must be equal to SPI_CLKCNT_N. In slave mode, it must be 0. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Configures the duty cycle of SPI_CLK (high level) in master transfer. It's recommended to configure this value to floor((SPI_CLKCNT_N + 1)/2 - 1). floor() here is to round a number down, e.g., floor(2.2) = 2. In slave mode, it must be 0. \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:17 - Configures the divider of SPI_CLK in master transfer. SPI_CLK frequency is 12_{\\textrm{apb_clk}}$/(SPI_CLKDIV_PRE + 1)/(SPI_CLKCNT_N + 1). \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:21 - Configures the pre-divider of SPI_CLK in master transfer. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkdiv_pre(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bit 30 - Configures use standard clock sampling edge or delay the sampling edge by half a cycle in master transfer.\\\\ 0: clock sampling edge is delayed by half a cycle.\\\\ 1: clock sampling edge is standard.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_edge_sel(&self) -> crate::BitReader<CLK_EDGE_SEL> {
        <crate::BitReader<CLK_EDGE_SEL>>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether or not the SPI_CLK is equal to APB_CLK in master transfer.\\\\ 0: SPI_CLK is divided from APB_CLK.\\\\ 1: SPI_CLK is eqaul to APB_CLK.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_equ_sysclk(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - In master transfer, this field must be equal to SPI_CLKCNT_N. In slave mode, it must be 0. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_l(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - Configures the duty cycle of SPI_CLK (high level) in master transfer. It's recommended to configure this value to floor((SPI_CLKCNT_N + 1)/2 - 1). floor() here is to round a number down, e.g., floor(2.2) = 2. In slave mode, it must be 0. \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_h(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:17 - Configures the divider of SPI_CLK in master transfer. SPI_CLK frequency is 12_{\\textrm{apb_clk}}$/(SPI_CLKDIV_PRE + 1)/(SPI_CLKCNT_N + 1). \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkcnt_n(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:21 - Configures the pre-divider of SPI_CLK in master transfer. Can be configured in CONF state."]
    #[inline(always)]
    pub fn clkdiv_pre(&mut self) -> crate::FieldWriter<'_, CLOCK_SPEC, 4> {
        <crate::FieldWriter<'_, CLOCK_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bit 30 - Configures use standard clock sampling edge or delay the sampling edge by half a cycle in master transfer.\\\\ 0: clock sampling edge is delayed by half a cycle.\\\\ 1: clock sampling edge is standard.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_edge_sel(&mut self) -> crate::BitWriter<'_, CLOCK_SPEC, CLK_EDGE_SEL> {
        <crate::BitWriter<'_, CLOCK_SPEC, CLK_EDGE_SEL>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not the SPI_CLK is equal to APB_CLK in master transfer.\\\\ 0: SPI_CLK is divided from APB_CLK.\\\\ 1: SPI_CLK is eqaul to APB_CLK.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn clk_equ_sysclk(&mut self) -> crate::BitWriter<'_, CLOCK_SPEC> {
        <crate::BitWriter<'_, CLOCK_SPEC>>::new(self, 31)
    }
}
#[doc = "`CLOCK` register"]
pub struct CLOCK_SPEC;
unsafe impl crate::RegisterSpec for CLOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_3043;
}
