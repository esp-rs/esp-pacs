#[doc = "Register `TIMG_CALI_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMG_CALI_CLK_CONF` writer"]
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
    #[doc = "Bits 0:2 - Configures the 32KHz clock for TIMER_GROUP.\\\\ 0 (default): RC32K_CLK\\\\ 1: XTAL32K_CLK\\\\ 2: OSC_SLOW_CLK\\\\ 3: RC_SLOW_CLK\\\\ 4: TIMG_SECURE_CLK\\\\"]
    #[inline(always)]
    pub fn timg_cali_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:7 - Configures the clock source for the TIMG_SECURE_CLK.\\\\ 0 (default):CPU_CLK\\\\ 1: AHB_CLK\\\\ 2: APB_CLK\\\\ 3: sec function clock\\\\ 4: mspi function clock\\\\ 5: iomux function clock\\\\ 6: parl io rx function clock\\\\ 7: parl io tx function clock\\\\ 8: spi2 function clock\\\\ 9: spi3 function clock\\\\"]
    #[inline(always)]
    pub fn timg_secure_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15 - When PCR_TIMG_CALI_CLK_SEL set as 4, This field PCR_TIMG_SECURE_CLK_DIV_NUM is used to set the divider number of TIMG_SECURE_CLK."]
    #[inline(always)]
    pub fn timg_secure_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the 32KHz clock for TIMER_GROUP.\\\\ 0 (default): RC32K_CLK\\\\ 1: XTAL32K_CLK\\\\ 2: OSC_SLOW_CLK\\\\ 3: RC_SLOW_CLK\\\\ 4: TIMG_SECURE_CLK\\\\"]
    #[inline(always)]
    pub fn timg_cali_clk_sel(&mut self) -> crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Configures the clock source for the TIMG_SECURE_CLK.\\\\ 0 (default):CPU_CLK\\\\ 1: AHB_CLK\\\\ 2: APB_CLK\\\\ 3: sec function clock\\\\ 4: mspi function clock\\\\ 5: iomux function clock\\\\ 6: parl io rx function clock\\\\ 7: parl io tx function clock\\\\ 8: spi2 function clock\\\\ 9: spi3 function clock\\\\"]
    #[inline(always)]
    pub fn timg_secure_clk_sel(&mut self) -> crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:15 - When PCR_TIMG_CALI_CLK_SEL set as 4, This field PCR_TIMG_SECURE_CLK_DIV_NUM is used to set the divider number of TIMG_SECURE_CLK."]
    #[inline(always)]
    pub fn timg_secure_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, TIMG_CALI_CLK_CONF_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`TIMG_CALI_CLK_CONF` register"]
pub struct TIMG_CALI_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMG_CALI_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0770;
}
