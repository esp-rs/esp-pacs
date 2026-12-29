#[doc = "Register `SEC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEC_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F64M_CLK\\\\ 3: PLL_F96M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SEL {
    #[doc = "0: XTAL_CLK (32 MHz)."]
    Xtal       = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast     = 1,
    #[doc = "2: XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    XtalX2f64m = 2,
    #[doc = "3: PLL_F96M_CLK (96 MHz)."]
    PllF96m    = 3,
}
impl From<CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SEL {}
impl crate::FieldReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SEL {
        match self.bits {
            0 => CLK_SEL::Xtal,
            1 => CLK_SEL::RcFast,
            2 => CLK_SEL::XtalX2f64m,
            3 => CLK_SEL::PllF96m,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SEL::RcFast
    }
    #[doc = "XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    #[inline(always)]
    pub fn is_xtal_x2f64m(&self) -> bool {
        *self == CLK_SEL::XtalX2f64m
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == CLK_SEL::PllF96m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK (32 MHz)."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::RcFast)
    }
    #[doc = "XTAL_X2_CLK / PLL_F64M_CLK (64 MHz)."]
    #[inline(always)]
    pub fn xtal_x2f64m(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::XtalX2f64m)
    }
    #[doc = "PLL_F96M_CLK (96 MHz)."]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::PllF96m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F64M_CLK\\\\ 3: PLL_F96M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(&self) -> crate::FieldReader<CLK_SEL> {
        <crate::FieldReader<CLK_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - The denominator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_numinator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:10 - The numerator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
    #[doc = "Bits 11:14 - The integral part of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F64M_CLK\\\\ 3: PLL_F96M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 2, CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 2, CLK_SEL, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&mut self) -> crate::BitWriter<'_, SEC_CONF_SPEC> {
        <crate::BitWriter<'_, SEC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:6 - The denominator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_numinator(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:10 - The numerator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_denominator(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 7)
    }
    #[doc = "Bits 11:14 - The integral part of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_num(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 11)
    }
}
#[doc = "`SEC_CONF` register"]
pub struct SEC_CONF_SPEC;
unsafe impl crate::RegisterSpec for SEC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
