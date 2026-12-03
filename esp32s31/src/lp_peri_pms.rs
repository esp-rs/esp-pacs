#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - lp_sysreg read/write control register"]
    #[inline(always)]
    pub const fn lp_sysreg_ctrl(self) -> LP_SYSREG_CTRL {
        unsafe { <LP_SYSREG_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - lp_aonclkrst read/write control register"]
    #[inline(always)]
    pub const fn lp_aonclkrst_ctrl(self) -> LP_AONCLKRST_CTRL {
        unsafe { <LP_AONCLKRST_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - lp_anaperi read/write control register"]
    #[inline(always)]
    pub const fn lp_anaperi_ctrl(self) -> LP_ANAPERI_CTRL {
        unsafe { <LP_ANAPERI_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - lp_huk read/write control register"]
    #[inline(always)]
    pub const fn lp_huk_ctrl(self) -> LP_HUK_CTRL {
        unsafe { <LP_HUK_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - lp_pmu read/write control register"]
    #[inline(always)]
    pub const fn lp_pmu_ctrl(self) -> LP_PMU_CTRL {
        unsafe { <LP_PMU_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - lp_touch_aon read/write control register"]
    #[inline(always)]
    pub const fn lp_touch_aon_ctrl(self) -> LP_TOUCH_AON_CTRL {
        unsafe { <LP_TOUCH_AON_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - lp_peri_pms read/write control register"]
    #[inline(always)]
    pub const fn lp_peri_pms_ctrl(self) -> LP_PERI_PMS_CTRL {
        unsafe { <LP_PERI_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - lp_tee read/write control register"]
    #[inline(always)]
    pub const fn lp_tee_ctrl(self) -> LP_TEE_CTRL {
        unsafe { <LP_TEE_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - lp_apm read/write control register"]
    #[inline(always)]
    pub const fn lp_apm_ctrl(self) -> LP_APM_CTRL {
        unsafe { <LP_APM_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - lp_timer read/write control register"]
    #[inline(always)]
    pub const fn lp_timer_ctrl(self) -> LP_TIMER_CTRL {
        unsafe { <LP_TIMER_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - lp_wdt read/write control register"]
    #[inline(always)]
    pub const fn lp_wdt_ctrl(self) -> LP_WDT_CTRL {
        unsafe { <LP_WDT_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - lp_clk_cali_sosc read/write control register"]
    #[inline(always)]
    pub const fn lp_clk_cali_sosc_ctrl(self) -> LP_CLK_CALI_SOSC_CTRL {
        unsafe { <LP_CLK_CALI_SOSC_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - lp_clk_cali_fosc read/write control register"]
    #[inline(always)]
    pub const fn lp_clk_cali_fosc_ctrl(self) -> LP_CLK_CALI_FOSC_CTRL {
        unsafe { <LP_CLK_CALI_FOSC_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - lp_pwr_reg read/write control register"]
    #[inline(always)]
    pub const fn lp_pwr_reg_ctrl(self) -> LP_PWR_REG_CTRL {
        unsafe { <LP_PWR_REG_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - lp_periclkrst read/write control register"]
    #[inline(always)]
    pub const fn lp_periclkrst_ctrl(self) -> LP_PERICLKRST_CTRL {
        unsafe { <LP_PERICLKRST_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - lp_iomux read/write control register"]
    #[inline(always)]
    pub const fn lp_iomux_ctrl(self) -> LP_IOMUX_CTRL {
        unsafe { <LP_IOMUX_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - lp_intr read/write control register"]
    #[inline(always)]
    pub const fn lp_intr_ctrl(self) -> LP_INTR_CTRL {
        unsafe { <LP_INTR_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - lp_efuse read/write control register"]
    #[inline(always)]
    pub const fn lp_efuse_ctrl(self) -> LP_EFUSE_CTRL {
        unsafe { <LP_EFUSE_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - lp_uart read/write control register"]
    #[inline(always)]
    pub const fn lp_uart_ctrl(self) -> LP_UART_CTRL {
        unsafe { <LP_UART_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - lp_i2c read/write control register"]
    #[inline(always)]
    pub const fn lp_i2c_ctrl(self) -> LP_I2C_CTRL {
        unsafe { <LP_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - lp_spi read/write control register"]
    #[inline(always)]
    pub const fn lp_spi_ctrl(self) -> LP_SPI_CTRL {
        unsafe { <LP_SPI_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - lp_i2cmst read/write control register"]
    #[inline(always)]
    pub const fn lp_i2cmst_ctrl(self) -> LP_I2CMST_CTRL {
        unsafe { <LP_I2CMST_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - lp_trng read/write control register"]
    #[inline(always)]
    pub const fn lp_trng_ctrl(self) -> LP_TRNG_CTRL {
        unsafe { <LP_TRNG_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - lp_adc read/write control register"]
    #[inline(always)]
    pub const fn lp_adc_ctrl(self) -> LP_ADC_CTRL {
        unsafe { <LP_ADC_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - lp_touch read/write control register"]
    #[inline(always)]
    pub const fn lp_touch_ctrl(self) -> LP_TOUCH_CTRL {
        unsafe { <LP_TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - lp_mailbox read/write control register"]
    #[inline(always)]
    pub const fn lp_mailbox_ctrl(self) -> LP_MAILBOX_CTRL {
        unsafe { <LP_MAILBOX_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - lp_tsens read/write control register"]
    #[inline(always)]
    pub const fn lp_tsens_ctrl(self) -> LP_TSENS_CTRL {
        unsafe { <LP_TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - lp_ahb_pdma read/write control register"]
    #[inline(always)]
    pub const fn lp_ahb_pdma_ctrl(self) -> LP_AHB_PDMA_CTRL {
        unsafe { <LP_AHB_PDMA_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - lp_dac read/write control register"]
    #[inline(always)]
    pub const fn lp_dac_ctrl(self) -> LP_DAC_CTRL {
        unsafe { <LP_DAC_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x200 - LP_PERI0 PMS configuration & info register"]
    #[inline(always)]
    pub const fn lp_peri0_0(self) -> LP_PERI0_0 {
        unsafe { <LP_PERI0_0>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - LP_PERI0 PMS exception addr record register"]
    #[inline(always)]
    pub const fn lp_peri0_1(self) -> LP_PERI0_1 {
        unsafe { <LP_PERI0_1>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - LP_PERI1 PMS configuration & info register"]
    #[inline(always)]
    pub const fn lp_peri1_0(self) -> LP_PERI1_0 {
        unsafe { <LP_PERI1_0>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - LP_PERI1 PMS exception addr record register"]
    #[inline(always)]
    pub const fn lp_peri1_1(self) -> LP_PERI1_1 {
        unsafe { <LP_PERI1_1>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x300 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x7f0 - Clock gating register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(2032).cast()) }
    }
    #[doc = "0x7f8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(2040).cast()) }
    }
    #[doc = "0x7fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "lp_sysreg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_sysreg_ctrl::R), [`W`](lp_sysreg_ctrl::W)."]
pub type LP_SYSREG_CTRL = crate::Reg<lp_sysreg_ctrl::LP_SYSREG_CTRL_SPEC>;
#[doc = "lp_sysreg read/write control register"]
pub mod lp_sysreg_ctrl;
#[doc = "lp_aonclkrst read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_aonclkrst_ctrl::R), [`W`](lp_aonclkrst_ctrl::W)."]
pub type LP_AONCLKRST_CTRL = crate::Reg<lp_aonclkrst_ctrl::LP_AONCLKRST_CTRL_SPEC>;
#[doc = "lp_aonclkrst read/write control register"]
pub mod lp_aonclkrst_ctrl;
#[doc = "lp_anaperi read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_anaperi_ctrl::R), [`W`](lp_anaperi_ctrl::W)."]
pub type LP_ANAPERI_CTRL = crate::Reg<lp_anaperi_ctrl::LP_ANAPERI_CTRL_SPEC>;
#[doc = "lp_anaperi read/write control register"]
pub mod lp_anaperi_ctrl;
#[doc = "lp_huk read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_huk_ctrl::R), [`W`](lp_huk_ctrl::W)."]
pub type LP_HUK_CTRL = crate::Reg<lp_huk_ctrl::LP_HUK_CTRL_SPEC>;
#[doc = "lp_huk read/write control register"]
pub mod lp_huk_ctrl;
#[doc = "lp_pmu read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_pmu_ctrl::R), [`W`](lp_pmu_ctrl::W)."]
pub type LP_PMU_CTRL = crate::Reg<lp_pmu_ctrl::LP_PMU_CTRL_SPEC>;
#[doc = "lp_pmu read/write control register"]
pub mod lp_pmu_ctrl;
#[doc = "lp_touch_aon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_touch_aon_ctrl::R), [`W`](lp_touch_aon_ctrl::W)."]
pub type LP_TOUCH_AON_CTRL = crate::Reg<lp_touch_aon_ctrl::LP_TOUCH_AON_CTRL_SPEC>;
#[doc = "lp_touch_aon read/write control register"]
pub mod lp_touch_aon_ctrl;
#[doc = "lp_peri_pms read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_peri_pms_ctrl::R), [`W`](lp_peri_pms_ctrl::W)."]
pub type LP_PERI_PMS_CTRL = crate::Reg<lp_peri_pms_ctrl::LP_PERI_PMS_CTRL_SPEC>;
#[doc = "lp_peri_pms read/write control register"]
pub mod lp_peri_pms_ctrl;
#[doc = "lp_tee read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_tee_ctrl::R), [`W`](lp_tee_ctrl::W)."]
pub type LP_TEE_CTRL = crate::Reg<lp_tee_ctrl::LP_TEE_CTRL_SPEC>;
#[doc = "lp_tee read/write control register"]
pub mod lp_tee_ctrl;
#[doc = "lp_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_apm_ctrl::R), [`W`](lp_apm_ctrl::W)."]
pub type LP_APM_CTRL = crate::Reg<lp_apm_ctrl::LP_APM_CTRL_SPEC>;
#[doc = "lp_apm read/write control register"]
pub mod lp_apm_ctrl;
#[doc = "lp_timer read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_timer_ctrl::R), [`W`](lp_timer_ctrl::W)."]
pub type LP_TIMER_CTRL = crate::Reg<lp_timer_ctrl::LP_TIMER_CTRL_SPEC>;
#[doc = "lp_timer read/write control register"]
pub mod lp_timer_ctrl;
#[doc = "lp_wdt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_wdt_ctrl::R), [`W`](lp_wdt_ctrl::W)."]
pub type LP_WDT_CTRL = crate::Reg<lp_wdt_ctrl::LP_WDT_CTRL_SPEC>;
#[doc = "lp_wdt read/write control register"]
pub mod lp_wdt_ctrl;
#[doc = "lp_clk_cali_sosc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_clk_cali_sosc_ctrl::R), [`W`](lp_clk_cali_sosc_ctrl::W)."]
pub type LP_CLK_CALI_SOSC_CTRL = crate::Reg<lp_clk_cali_sosc_ctrl::LP_CLK_CALI_SOSC_CTRL_SPEC>;
#[doc = "lp_clk_cali_sosc read/write control register"]
pub mod lp_clk_cali_sosc_ctrl;
#[doc = "lp_clk_cali_fosc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_clk_cali_fosc_ctrl::R), [`W`](lp_clk_cali_fosc_ctrl::W)."]
pub type LP_CLK_CALI_FOSC_CTRL = crate::Reg<lp_clk_cali_fosc_ctrl::LP_CLK_CALI_FOSC_CTRL_SPEC>;
#[doc = "lp_clk_cali_fosc read/write control register"]
pub mod lp_clk_cali_fosc_ctrl;
#[doc = "lp_pwr_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_pwr_reg_ctrl::R), [`W`](lp_pwr_reg_ctrl::W)."]
pub type LP_PWR_REG_CTRL = crate::Reg<lp_pwr_reg_ctrl::LP_PWR_REG_CTRL_SPEC>;
#[doc = "lp_pwr_reg read/write control register"]
pub mod lp_pwr_reg_ctrl;
#[doc = "lp_periclkrst read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_periclkrst_ctrl::R), [`W`](lp_periclkrst_ctrl::W)."]
pub type LP_PERICLKRST_CTRL = crate::Reg<lp_periclkrst_ctrl::LP_PERICLKRST_CTRL_SPEC>;
#[doc = "lp_periclkrst read/write control register"]
pub mod lp_periclkrst_ctrl;
#[doc = "lp_iomux read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_iomux_ctrl::R), [`W`](lp_iomux_ctrl::W)."]
pub type LP_IOMUX_CTRL = crate::Reg<lp_iomux_ctrl::LP_IOMUX_CTRL_SPEC>;
#[doc = "lp_iomux read/write control register"]
pub mod lp_iomux_ctrl;
#[doc = "lp_intr read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_intr_ctrl::R), [`W`](lp_intr_ctrl::W)."]
pub type LP_INTR_CTRL = crate::Reg<lp_intr_ctrl::LP_INTR_CTRL_SPEC>;
#[doc = "lp_intr read/write control register"]
pub mod lp_intr_ctrl;
#[doc = "lp_efuse read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_efuse_ctrl::R), [`W`](lp_efuse_ctrl::W)."]
pub type LP_EFUSE_CTRL = crate::Reg<lp_efuse_ctrl::LP_EFUSE_CTRL_SPEC>;
#[doc = "lp_efuse read/write control register"]
pub mod lp_efuse_ctrl;
#[doc = "lp_uart read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_uart_ctrl::R), [`W`](lp_uart_ctrl::W)."]
pub type LP_UART_CTRL = crate::Reg<lp_uart_ctrl::LP_UART_CTRL_SPEC>;
#[doc = "lp_uart read/write control register"]
pub mod lp_uart_ctrl;
#[doc = "lp_i2c read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_i2c_ctrl::R), [`W`](lp_i2c_ctrl::W)."]
pub type LP_I2C_CTRL = crate::Reg<lp_i2c_ctrl::LP_I2C_CTRL_SPEC>;
#[doc = "lp_i2c read/write control register"]
pub mod lp_i2c_ctrl;
#[doc = "lp_spi read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_spi_ctrl::R), [`W`](lp_spi_ctrl::W)."]
pub type LP_SPI_CTRL = crate::Reg<lp_spi_ctrl::LP_SPI_CTRL_SPEC>;
#[doc = "lp_spi read/write control register"]
pub mod lp_spi_ctrl;
#[doc = "lp_i2cmst read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_i2cmst_ctrl::R), [`W`](lp_i2cmst_ctrl::W)."]
pub type LP_I2CMST_CTRL = crate::Reg<lp_i2cmst_ctrl::LP_I2CMST_CTRL_SPEC>;
#[doc = "lp_i2cmst read/write control register"]
pub mod lp_i2cmst_ctrl;
#[doc = "lp_trng read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_trng_ctrl::R), [`W`](lp_trng_ctrl::W)."]
pub type LP_TRNG_CTRL = crate::Reg<lp_trng_ctrl::LP_TRNG_CTRL_SPEC>;
#[doc = "lp_trng read/write control register"]
pub mod lp_trng_ctrl;
#[doc = "lp_adc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_adc_ctrl::R), [`W`](lp_adc_ctrl::W)."]
pub type LP_ADC_CTRL = crate::Reg<lp_adc_ctrl::LP_ADC_CTRL_SPEC>;
#[doc = "lp_adc read/write control register"]
pub mod lp_adc_ctrl;
#[doc = "lp_touch read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_touch_ctrl::R), [`W`](lp_touch_ctrl::W)."]
pub type LP_TOUCH_CTRL = crate::Reg<lp_touch_ctrl::LP_TOUCH_CTRL_SPEC>;
#[doc = "lp_touch read/write control register"]
pub mod lp_touch_ctrl;
#[doc = "lp_mailbox read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_mailbox_ctrl::R), [`W`](lp_mailbox_ctrl::W)."]
pub type LP_MAILBOX_CTRL = crate::Reg<lp_mailbox_ctrl::LP_MAILBOX_CTRL_SPEC>;
#[doc = "lp_mailbox read/write control register"]
pub mod lp_mailbox_ctrl;
#[doc = "lp_tsens read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_tsens_ctrl::R), [`W`](lp_tsens_ctrl::W)."]
pub type LP_TSENS_CTRL = crate::Reg<lp_tsens_ctrl::LP_TSENS_CTRL_SPEC>;
#[doc = "lp_tsens read/write control register"]
pub mod lp_tsens_ctrl;
#[doc = "lp_ahb_pdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_ahb_pdma_ctrl::R), [`W`](lp_ahb_pdma_ctrl::W)."]
pub type LP_AHB_PDMA_CTRL = crate::Reg<lp_ahb_pdma_ctrl::LP_AHB_PDMA_CTRL_SPEC>;
#[doc = "lp_ahb_pdma read/write control register"]
pub mod lp_ahb_pdma_ctrl;
#[doc = "lp_dac read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_dac_ctrl::R), [`W`](lp_dac_ctrl::W)."]
pub type LP_DAC_CTRL = crate::Reg<lp_dac_ctrl::LP_DAC_CTRL_SPEC>;
#[doc = "lp_dac read/write control register"]
pub mod lp_dac_ctrl;
#[doc = "LP_PERI0 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](lp_peri0_0::R), [`W`](lp_peri0_0::W)."]
pub type LP_PERI0_0 = crate::Reg<lp_peri0_0::LP_PERI0_0_SPEC>;
#[doc = "LP_PERI0 PMS configuration & info register"]
pub mod lp_peri0_0;
#[doc = "LP_PERI0 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](lp_peri0_1::R)."]
pub type LP_PERI0_1 = crate::Reg<lp_peri0_1::LP_PERI0_1_SPEC>;
#[doc = "LP_PERI0 PMS exception addr record register"]
pub mod lp_peri0_1;
#[doc = "LP_PERI1 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](lp_peri1_0::R), [`W`](lp_peri1_0::W)."]
pub type LP_PERI1_0 = crate::Reg<lp_peri1_0::LP_PERI1_0_SPEC>;
#[doc = "LP_PERI1 PMS configuration & info register"]
pub mod lp_peri1_0;
#[doc = "LP_PERI1 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](lp_peri1_1::R)."]
pub type LP_PERI1_1 = crate::Reg<lp_peri1_1::LP_PERI1_1_SPEC>;
#[doc = "LP_PERI1 PMS exception addr record register"]
pub mod lp_peri1_1;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "Clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "Clock gating register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_9240`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
