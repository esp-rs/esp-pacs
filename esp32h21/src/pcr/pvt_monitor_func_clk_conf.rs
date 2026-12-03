#[doc = "Register `PVT_MONITOR_FUNC_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PVT_MONITOR_FUNC_CLK_CONF` writer"]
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
    #[doc = "Bits 0:3 - The integral part of the frequency divider factor of the pvt_monitor function clock."]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 20 - set this field to select clock-source. 0: XTAL, 1(default): 160MHz drived by SPLL divided by 3."]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - Set 1 to enable source clock of pvt sitex"]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - The integral part of the frequency divider factor of the pvt_monitor function clock."]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 20 - set this field to select clock-source. 0: XTAL, 1(default): 160MHz drived by SPLL divided by 3."]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 22 - Set 1 to enable source clock of pvt sitex"]
    #[inline(always)]
    pub fn pvt_monitor_func_clk_en(
        &mut self,
    ) -> crate::BitWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, PVT_MONITOR_FUNC_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`PVT_MONITOR_FUNC_CLK_CONF` register"]
pub struct PVT_MONITOR_FUNC_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for PVT_MONITOR_FUNC_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
